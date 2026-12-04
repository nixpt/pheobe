//! Format-on-write — bro's `tools/format.rs` table (BRO-93) ported to
//! pheobe's sync std-only shape. After `write`/`edit` touch a file, run the
//! file's formatter if installed so edits land in canonical style instead of
//! trusting the model to format. Best-effort by design: a missing binary is
//! a silent skip; a formatter that is there but will not start, or fails, is
//! a doubt note in the tool result — never a tool failure.
//! Kill-switch: `PHEOBE_FORMAT=off`.

use std::io::ErrorKind;
use std::path::Path;
use std::process::{Command, Output};
use std::time::Duration;

/// (name, extensions, argv template with $FILE). First extension match wins.
/// Prettier is repo-local by design: it's a project dependency, resolved to
/// `<worktree>/node_modules/.bin/prettier` at run time.
const FORMATTERS: &[(&str, &[&str], &[&str])] = &[
    ("rustfmt", &["rs"], &["rustfmt", "$FILE"]),
    ("gofmt", &["go"], &["gofmt", "-w", "$FILE"]),
    ("black", &["py"], &["black", "-q", "$FILE"]),
    (
        "prettier",
        &["ts", "tsx", "js", "jsx", "mjs", "cjs"],
        &["prettier", "--write", "$FILE"],
    ),
];

/// Pure resolver: formatter name + concrete argv for a path.
pub fn formatter_for(wt: &Path, path: &Path) -> Option<(&'static str, Vec<String>)> {
    let ext = path.extension()?.to_str()?.to_ascii_lowercase();
    for (name, exts, argv) in FORMATTERS {
        if exts.contains(&ext.as_str()) {
            let out: Vec<String> = argv
                .iter()
                .map(|a| match *a {
                    "$FILE" => path.display().to_string(),
                    "prettier" if *name == "prettier" => wt
                        .join("node_modules")
                        .join(".bin")
                        .join("prettier")
                        .display()
                        .to_string(),
                    _ => (*a).to_string(),
                })
                .collect();
            return Some((name, out));
        }
    }
    None
}

fn enabled() -> bool {
    !switched_off(std::env::var("PHEOBE_FORMAT").ok().as_deref())
}

/// `PHEOBE_FORMAT=off` (any case, surrounding space ignored) turns it off.
fn switched_off(v: Option<&str>) -> bool {
    v.is_some_and(|v| v.trim().eq_ignore_ascii_case("off"))
}

/// Retries after ETXTBSY, and the wait before each (ms × attempt).
const BUSY_RETRIES: u32 = 3;
const BUSY_WAIT_MS: u64 = 25;

/// Run the formatter. ETXTBSY means some process still holds the binary open
/// for write (a package manager mid-install, or a fork that has not reached
/// exec yet): it clears by itself, so retry briefly. Every other error is
/// returned as is.
fn run(wt: &Path, argv: &[String]) -> std::io::Result<Output> {
    let mut attempt = 0;
    loop {
        match Command::new(&argv[0])
            .args(&argv[1..])
            .current_dir(wt)
            .output()
        {
            Err(e) if e.kind() == ErrorKind::ExecutableFileBusy && attempt < BUSY_RETRIES => {
                attempt += 1;
                std::thread::sleep(Duration::from_millis(BUSY_WAIT_MS * u64::from(attempt)));
            }
            r => return r,
        }
    }
}

/// Best-effort format of a just-written/edited file. `Some(note)` carries the
/// tool-result tail: a formatted note, or a doubt note when the formatter
/// fails or will not start. Not installed (NotFound) / disabled / no formatter
/// for the extension → `None`. Never fails the tool call.
pub fn format_on_write(wt: &Path, path: &Path) -> Option<String> {
    if !enabled() {
        return None;
    }
    let (name, argv) = formatter_for(wt, path)?;
    let out = match run(wt, &argv) {
        Ok(o) => o,
        // not installed: silent skip
        Err(e) if e.kind() == ErrorKind::NotFound => return None,
        // installed but would not start (permissions, still busy, bad
        // interpreter…): the file is unformatted, so say so
        Err(e) => {
            return Some(format!(
                " (doubt: formatter {name} could not start for {} — file left as written: {})",
                path.display(),
                crate::llm::truncate(&e.to_string(), 160)
            ))
        }
    };
    if out.status.success() {
        return Some(format!(" (formatted with {name})"));
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let first = stderr.lines().next().unwrap_or("").trim();
    Some(format!(
        " (doubt: formatter {name} failed on {} — file left as written: {})",
        path.display(),
        crate::llm::truncate(first, 160)
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatter_table_claims_by_extension() {
        let wt = Path::new("/tmp");
        let (n, argv) = formatter_for(wt, Path::new("src/lib.rs")).unwrap();
        assert_eq!(n, "rustfmt");
        assert_eq!(argv, vec!["rustfmt".to_string(), "src/lib.rs".to_string()]);

        let (n, argv) = formatter_for(wt, Path::new("pkg/app.go")).unwrap();
        assert_eq!(n, "gofmt");
        assert_eq!(
            argv,
            vec![
                "gofmt".to_string(),
                "-w".to_string(),
                "pkg/app.go".to_string()
            ]
        );

        let (n, _) = formatter_for(wt, Path::new("m/x.py")).unwrap();
        assert_eq!(n, "black");

        let (n, argv) = formatter_for(wt, Path::new("web/app.ts")).unwrap();
        assert_eq!(n, "prettier");
        assert!(
            argv[0].ends_with("node_modules/.bin/prettier"),
            "got: {argv:?}"
        );

        assert!(formatter_for(wt, Path::new("data.bin")).is_none());
        assert!(formatter_for(wt, Path::new("noext")).is_none());
    }

    #[test]
    fn table_has_no_duplicate_extension_claims() {
        let mut seen = std::collections::BTreeSet::new();
        for (_, exts, _) in FORMATTERS {
            for e in *exts {
                assert!(seen.insert(*e), "duplicate formatter for {e}");
            }
        }
    }

    #[test]
    fn off_switch_and_doubt_note() {
        let dir = std::env::temp_dir().join(format!("pheobe-fmt-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();

        // off-switch (BRO-93 precedent: BRO_FORMAT=off). Checked on the
        // parser, not by setting the variable: the env is process-wide and
        // other tests format files in parallel.
        assert!(switched_off(Some("off")) && switched_off(Some(" OFF\n")));
        assert!(!switched_off(None) && !switched_off(Some("on")) && !switched_off(Some("")));

        // unmapped extension → silent skip even when enabled
        assert!(format_on_write(&dir, Path::new("data.bin")).is_none());

        // formatter failure = doubt note, never a tool failure: fake prettier
        std::fs::create_dir_all(dir.join("node_modules/.bin")).unwrap();
        crate::tests::write_shim(
            &dir.join("node_modules/.bin"),
            "prettier",
            "echo 'boom' >&2\nexit 3\n",
        );
        let note = format_on_write(&dir, Path::new("web/app.js")).unwrap();
        assert!(
            note.contains("doubt") && note.contains("prettier") && note.contains("boom"),
            "got: {note}"
        );

        std::fs::remove_dir_all(&dir).ok();
    }

    fn scratch(tag: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("pheobe-fmt-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("node_modules/.bin")).unwrap();
        dir
    }

    #[test]
    fn not_installed_is_a_silent_skip() {
        let dir = scratch("missing");
        // prettier resolves to <wt>/node_modules/.bin/prettier, which is absent
        assert!(format_on_write(&dir, Path::new("web/app.js")).is_none());
        std::fs::remove_dir_all(&dir).ok();
    }

    #[cfg(unix)]
    #[test]
    fn present_but_not_executable_is_a_doubt_note() {
        use std::os::unix::fs::PermissionsExt;
        let dir = scratch("noexec");
        let bin = dir.join("node_modules/.bin/prettier");
        std::fs::write(&bin, "#!/bin/sh\nexit 0\n").unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o644)).unwrap();
        let note = format_on_write(&dir, Path::new("web/app.js")).expect("doubt note, not a skip");
        assert!(
            note.contains("doubt") && note.contains("could not start"),
            "got: {note}"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    /// A write fd held on the formatter (as a forked child or an installer
    /// would) makes exec fail with ETXTBSY; once it closes, the retry runs it.
    #[cfg(unix)]
    #[test]
    fn busy_formatter_is_retried() {
        use std::io::Write;
        use std::os::unix::fs::OpenOptionsExt;
        let dir = scratch("busy");
        let bin = dir.join("node_modules/.bin/prettier");
        let mut f = std::fs::OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .mode(0o755)
            .open(&bin)
            .unwrap();
        f.write_all(b"#!/bin/sh\nexit 0\n").unwrap();
        // the fd is still open: exec would be ETXTBSY right now
        let busy = Command::new(&bin).status().unwrap_err();
        assert_eq!(busy.kind(), ErrorKind::ExecutableFileBusy, "{busy}");
        let closer = std::thread::spawn(move || {
            std::thread::sleep(Duration::from_millis(BUSY_WAIT_MS / 2));
            drop(f);
        });
        let note = format_on_write(&dir, Path::new("web/app.js"));
        closer.join().unwrap();
        assert_eq!(note.as_deref(), Some(" (formatted with prettier)"));
        std::fs::remove_dir_all(&dir).ok();
    }
}
