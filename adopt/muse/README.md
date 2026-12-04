# pheobe — Muse adoption kit

Muse adopts pheobe in host mode only: Muse's model drives, pheobe
provisions an isolated git worktree and gates the exit on a mechanical
`done_when` check. There is no worker engine in this direction, since
pheobe cannot drive Muse as a subprocess the way it drives a CLI.

## Install

`pheobe adopt muse` prints this file, `skill.md`, and `skill.yaml`.
Copy the skill into Muse's custom skills folder:

```sh
SKILLS="$HOME/workspace"/custom-skills    # Muse's custom skills folder
mkdir -p "$SKILLS/pheobe"
cp skill.md "$SKILLS/pheobe/SKILL.md"
cp skill.yaml "$SKILLS/pheobe/skill.yaml"
```

Standalone install with the same files, plus a human install guide, lives
at https://github.com/pranix/muse-pheobe.

Make sure the `pheobe` binary is on PATH first (`cargo install pheobe`,
or a pinned prebuilt release tarball verified against its SHA256SUMS).
Host mode needs no endpoint: `PHEOBE_BASE_URL`, `PHEOBE_MODEL`, and
`PHEOBE_API_KEY` are self-mode settings only.

## How it works

Ask Muse for one concrete coding task with a mechanical done condition.
Muse writes a task file, runs `pheobe host setup` to provision the
worktree, does the work there with its own tools, gates the exit with
`pheobe host finish`, and ends with one JSON handoff report. Pheobe never
edits the source checkout, and Muse never merges the branch; the parent
merges. The skill file states the full workflow, the task file fields,
and the rules (scope is `paths_allow` only, two failed repairs on one
failure means the plan is wrong).

## The shared JSON contract

Every run returns the standard handoff report:

```json
{
  "ok": true,
  "task": "<task description>",
  "branch": "pheobe/<slug>-<id>",
  "worktree": "<path to isolated worktree>",
  "commits": ["<sha message>"],
  "tests": { "ran": "<verification command>", "passed": true },
  "summary": "<one paragraph summary>",
  "next_steps": ["<actions for the parent>"],
  "doubts": ["<unverified assumptions>"],
  "blocked": "<verbatim blocker if ok is false>"
}
```

Verified against pheobe 1.3.1 with a live host setup and finish run
(pass, fail, and intake rejection of a task file without `done_when`).
1.3.2 changes nothing in host mode.
