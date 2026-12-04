# Pheobe host mode

## When to use

- Use pheobe host mode for one concrete coding task with a mechanical done condition, such as a bugfix, a small feature, or a refactor with a test command that exits 0 when done.

- Use it when the work must stay isolated, since pheobe provisions its own git worktree and never edits the source checkout.

- Skip it for exploratory research, architectural discussion, or a vague ask with no measurable exit gate.

- Skip self mode here, since self mode runs pheobe as the engine on its own endpoint and this skill covers host mode only.

## Prerequisites

- Install the pheobe binary and keep it on PATH, with `cargo install pheobe` or a pinned prebuilt release tarball verified against its SHA256SUMS.

- Confirm the install with `pheobe --version` before the first run of a session.

- Host mode needs no endpoint, so leave PHEOBE_BASE_URL, PHEOBE_MODEL, and PHEOBE_API_KEY unset unless a self mode run needs them.

- Work from a git repository, since pheobe provisions a worktree from it.

## Write the task file

- Write one JSON task file for the task, such as /tmp/pheobe-task.json, with the fields in the [task file example](https://github.com/nixpt/pheobe#quick-start).

- Give done_when a command that exits 0 only when the work is done, and keep paths_allow tight to the files the task may touch.

- Set a branch name for the work, such as pheobe/short-task-slug, and a ttl that bounds the run.

- Refuse a vague task at this stage, since intake rejects a file without done_when and returns no JSON.

## Provision the worktree

- Run `pheobe host setup <task.json>` with `muse.exec` and read the JSON it prints.

- Treat a nonzero exit as an intake failure, read the stderr message, and fix the task file instead of working around it.

- Take branch and worktree from the JSON, and use the worktree path exactly as printed even when it contains `..`.

- Do every edit, test run, and commit inside that worktree, never inside the source checkout.

## Do the work

- Read the repo conventions in the worktree, such as AGENTS.md, before editing.

- Write the smallest plan that reaches done_when, with each step ending in a checkable state.

- Make the edits with `muse.read`, `muse.write`, and `muse.exec`, and keep the diff minimal.

- Run the done_when command yourself and parse real pass or fail from its output.

- Run `pheobe host finish <task.json> --worktree <path>` to gate the exit, since it also enforces paths_allow.

- Treat exit 0 with ok true as a pass, and exit 1 with ok false as a fail that names the failing check.

- On failure form the next hypothesis, amend the plan, and retry, and treat two failed repairs on one failure as a wrong plan.

- Commit the work with conventional commit messages and the trailer `Pheobe-Task: <id>`.

- Never merge the branch yourself, since the parent merges and pheobe never merges to primary branches.

## Hand off

- End with one JSON report in the shape of the [shared JSON contract](https://github.com/nixpt/pheobe/blob/main/adopt/README.md#the-shared-json-contract), with ok, task, branch, worktree, commits, tests, summary, next steps, and doubts.

- Read commits and doubts before reporting success, and surface any unverified assumption in doubts.

- Report ok false with the verbatim failure reason when the gate fails, and do not retry blindly.

## Available connectors

- Use `muse.connector_search` to find other connectors and `muse.skill_search` to find related skills.

- If nothing here fits, look on the web for a maintained API or MCP server and set it up with [Custom Connectors and MCPs](/opt/muse/skills/custom-connector-setup/SKILL.md), or build a custom connector.

## Websites

- [nixpt/pheobe](https://github.com/nixpt/pheobe) for release notes, the host mode commands, and the adoption kits. Carry the version and the command table into a browser task and verify the install steps there.

- [nixpt/run-pheobe](https://github.com/nixpt/run-pheobe) for the GitHub Action that runs pheobe in self mode in CI. Carry the version pin and the task inputs into a browser task and verify them there.

## Alternatives for better results

- Work directly in the source checkout for a task too small to isolate, such as a one line typo fix with an obvious test.

- Define a mechanical done condition before reaching for pheobe, since a task without one cannot pass the gate.

- Split a large task into smaller gated tasks when one done_when command cannot cover the whole change.
