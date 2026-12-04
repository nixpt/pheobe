---
name: pheobe
purpose: A coding workhorse with no face — task JSON in, worktree branch + handoff report out. Built to be adopted as a subagent by any harness.
dcp: DCP/1.0
---

# Context

<!-- The DCP instruction layer: what an agent should *do* in this repo.
     Source of truth — adapters (CLAUDE.md / AGENTS.md / …) are generated
     from this file via `dejavue export --target <tool>`. -->

## Operating Rules

- Maintainers: read `.jagent/planning/RULES.md` first (a private workspace copy; `.jagent/` is not tracked in this public repo, see #21) — one worktree per ticket, never commit to `main`, verify a ticket's status before working it, file new defects as their own issue, LOC budget 500 soft / 1000 hard.
- Coordinate live through `scripts/pheobe-sync` (`read --tail 30` on arrival, `claim` before overlapping edits, `done` at handoff). Several agents work this repo at once.
- Planned work is a `PHEOBE-N` ticket in the private `.jagent/planning/tickets/`; observed defects are `.jagent/issues/NN-*.md`; the board is `.jagent/planning/TASKS.md`. Outside contributors use GitHub issues.
- The handoff report is the contract. Mechanical fields (`branch`, `commits`, `tests`) are always computed by pheobe, never taken from a model's prose.
- `CLAUDE.md` / `AGENTS.md` are generated from this file (`dejavue export --target claude|codex --replace`); fix this file and regenerate, never the adapter file.

## Build / Test

- `cargo test` (adapter tests exec shell shims via `write_shim` tmp+rename so a parallel fork cannot ETXTBSY the dest), `cargo clippy --all-targets -- -D warnings`, `cargo fmt --check`, `cargo package --no-verify`. CI (`ci.yml`) runs exactly those; `release.yml` runs them again before any version bump.
- Version moves with the work: a `feat:` merge to `main` mints a minor, `fix:` a patch, `!`/`BREAKING CHANGE` a major, everything else nothing; the tag is then published to crates.io by `publish.yml` over OIDC. Never hand-edit `version` in `Cargo.toml` (`docs/RELEASING.md`).
- No path or git deps — the crate must build from its own tarball (`cargo publish --dry-run`).

## Architecture Map

- `src/run.rs` — `run_task`: intake → worktree → orient (knowledge brief, structural brief, learned nudges) → engine → mechanical gates (allowlist, commit, done_when) → report. The one surface `pheobe run` and `pheobe acp` share.
- `src/agent.rs` — the self-mode loop (tool-calls: plan_tracker / verify / handoff) and `run_worker` (one prompt out to an external engine, one run back). `PromptMode::{SelfLoop, Worker}` render the two rule sets.
- `src/worker*.rs` — `Worker` trait + adapters: opencode, claude, claude-sdk, codex, cursor, kimi, agy, cline, copilot. Each spawns that harness's CLI; `worker::extract_json_tail` normalises the engine's final message.
- `src/worktree.rs` — provision (buckets > git worktree; inside the repo at `.jagent/worktrees/<branch>` for fleet repos, PHEOBE-51), allowlist check, pathspec commit with `Pheobe-Task:` trailer, `commits_since` base.
- `src/verify.rs` + `src/testparse.rs` — `done_when` execution and runner-aware pass/fail parsing.
- `src/host.rs` — host-mode supervisor (`pheobe host setup|finish`) so an adopting harness's model gets pheobe's kitchen and exit gate.
- `src/acp.rs` — Agent Client Protocol server over stdio (`bro synapse dispatch -- pheobe acp --stdio`).
- `src/knowledge.rs` — the research drive (`knowledge/` seeds `~/.pheobe/knowledge`); `src/learn.rs` + `src/memory.rs` — closed-loop lessons, `PHEOBE_MEMORY=none|local|host`.
- `adopt/<harness>/` — one adoption kit per harness; `pheobe adopt <name>` prints it. `persona/pheobe.md` is the system prompt's identity layer.

## Memory

Decisions, blockers, and constraints are captured in `.dejavue/` — run
`dejavue context` for the boot packet and `dejavue recall <query>` to search.
