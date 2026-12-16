# Changelog

Releases are plain SemVer git tags (`1.1.0`). Each plugin also carries its
own `version` in `.claude-plugin/plugin.json`, bumped when that plugin
changes.

## Unreleased

- **Lexical source evidence:** `delegate verify-sources` now emits versioned lexical outcomes, source digests and retrieval times with a separate unassessed semantic status. Bounded reads reject oversize/binary input; local containment uses directory handles on Unix and Windows (Windows native qualification pending). Historical unversioned `confirmed` output must be rerun and is never semantic certification.

- **Bounded ledger frame reads:** registration and observation loads decode one bounded raw frame at a time while preserving v1 size, newline and validation behavior. Decoded history still remains in memory; storage-v2 and full-scale qualification remain pending.

- **Ledger replay performance:** indexed contribution membership and cached normalized quality preserve ordering/counters while removing redundant scans. Receipt verification hashes covered journal bytes once across sorted/coalesced cutoffs without rewriting receipts. A matched 30k-event debug diagnostic improved from 17.18 s to 9.30 s; the reference 100k/16-writer target remains unqualified.

- **Portable usage evidence (046 continuation):** versioned sanitized export and digest-pinned import/dry-run preserve per-run model/provider/role/scope metadata in a separate private archive. Imported evidence stays unverified and never changes current execution totals. A measured replay baseline records the remaining journal-capacity and scale gaps.

- **Usage recovery and snapshots (046 US3 slice):** `usage recover` offers digest-pinned dry-run/apply for torn tails with durable quarantine; `usage snapshot` publishes immutable content-addressed local evidence with predecessor and journal-prefix validation. Snapshot retries refuse missing bound evidence. Bulk import, real crash/scale qualification and task-acceptance receipts remain pending.

- **Usage ingestion (046 US2):** `ai-gent usage ingest` records bounded observations, normalizes inclusive/disjoint cache semantics, rejects contradictory counters and deduplicates request/turn/session contributions. Replay separates exclusive, shared and unattributed totals, preserving unknown counters and local assurance. Live collectors, protected authorization, receipts and task-completion enforcement remain pending.

### Added

- **Task registration (046 US1):** `ai-gent usage register|segment|transition|replay` records scoped task/attempt/run identities, reported or unknown provider/model segments, and execution state in a private checksummed journal. Retries are idempotent and stale generations/conflicting identities are refused. Token collection, receipts and accepted-task enforcement remain pending.

- **`ai-gent repo board list|show|fields` (spec 045, slice 1: the reads):** GitHub Projects v2 over GraphQL and GitLab issue boards (label mode by default, work item Status mode opt-in and fixtures-only) through the existing request path, so the GraphQL read check classifies every board query as a read. One canonical model (`todo`, `doing`, `review`, `done`) on both platforms, a git-excluded `.ai-gent/board.yaml` read by a small hand-written parser that refuses anything outside its subset with the line number, cursor and page pagination capped by `--max-pages` (`truncated` is reported), and `--json`. `--write` on a read is a usage error. Azure DevOps, Jira, Forgejo and Bitbucket refuse with the plan. `set` and `add` come in the next slice.
- Rust-owned parity fixtures (`rust/fixtures/repo/board-*.json`, `"owner": "rust"`) with scripted stub routes and per-run files; `scripts/test-parity-repo.py` leaves them alone.

### Changed

- **project:** the Workers pane lists a failed or stalled worker under ATTENTION only (it no longer repeats in WORKERS; the counts, header and History are unchanged), gives ATTENTION and WORKERS their own row budgets (an open History shares the WORKERS one), shows `Idle reason: not recorded` when nothing runs or waits and `Cause: not recorded` on a failed worker without a verdict reason, and tones only the glyph and the state word of a row (one press target per row); `/reload-plugins` is needed after the merge (spec 044, Workers slice)
- **agents:** the Worktrees board draws divergence as `↑a ↓b` (ASCII `^a vb` with the new `worktreeBoardAscii` option, `?` when unknown) with a one-line legend, says a failing check once per row (the `failing` mark; `checks failing` is gone), opens a row on press to its full branch, path, divergence, pull request and checks (`/worktree-board` text prints every row open), and keeps freshness per source: a failed local or GitHub read keeps the last rows and says `local: cached` or `GitHub: cached, read failed at <time>; last good <time>`; `/reload-plugins` is needed after the merge (spec 044, Worktrees slice)
- **Integration branch:** `dev` is renamed `develop` (the owner's decision: no alias, 3.0.0 ships with `main` and `develop` only). The release job's back-merge targets `develop` and, when the protected branch refuses the push, warns that a pull request from `main` to `develop` is needed; Docs CI runs on pushes to `main` and `develop`; the git:workflow skill and its references, the README, `shared/releasing.md` and the docs site name `develop`; `ai-gent tokens` and `token_report.py` read stage markers from `origin/develop` first, and the delegate review base tries `develop` before `main`. The guards, the branch chain and the worktree tools still accept `dev` as well, so a repository that keeps it works unchanged.

## 2.28.0 — 2026-11-15

### Added

- **opencode guard:** from a package install the plugin decides through `ai-gent guard --guard all --format opencode` (2 s timeout); a missing, crashing, slow or unreadable binary becomes an `ask` naming the install command, never an allow. A git clone keeps `rules.mjs` (spec 033 T060)
- **git, db, secrets, repo, devcontainer:** in a package install each `guard.sh` begins with a launcher head (`shared/guard-launcher.sh`) that runs `ai-gent guard --guard <id>` with the hook's stdin and a 2 s budget (`timeout`, when present); a missing binary, an exit without a decision or an overrun becomes an `ask` with the install command, never an allow or a deny. A clone runs the shell logic below the head unchanged. `scripts/consistency.py` keeps the five heads equal to the shared file; the fixtures run through the shell guards, the launcher and the binary with equal counts, and the five `test-*guard.sh` check the three failure cases (spec 033 T050-T052)
- **secrets:** a personal allowlist for `pass show` (`$AI_GENT_PASS_ALLOW`, else `~/.config/ai-gent/pass-allow`): the guard lets the agent run `pass show <entry>`, with no flags, for an entry or prefix the user lists, never under `ai-gent/db/`; it asks about any Bash command that mentions the file, and the denial says where to list the entry (the OpenCode rules and the parity test follow)
- **project:** the Workers pane draws the slots over the cap as `[!]` cells in the error colour instead of the default warning yellow, with `N over the limit` and the figure in that colour too, and the pipeline pane's `Workers:` line takes the error tone when slots exceed the cap; where the cells don't fit (a pane under 60 columns, a cap or use above 12) the capacity is one error-toned line, and `/workers` text is unchanged apart from the extra cells; the meter and the over-limit logic count only delegated tracks (session subagents are listed and shown as `+N subagents` beside the meter, never in the figure or the error colour), and a cap that cannot be read or is invalid shows `N in use (limit unknown)` dim instead of a guessed 3 (spec 042)
- **git, repo:** an autonomy grant, `.ai-gent/autonomy` (`expires`, `branches`, `actions`), written only by the user: while it lasts the guards stop asking for a push of a work branch or `develop`, `gh pr create --base <covered branch>`, a PR merge and issue create, comment and edit, and `reporun` refuses a merge into a branch the grant does not cover; nothing above `develop`, no tag or release, and none of the denies is lifted, and the `git` guard denies an agent writing the file. The shell guards, the OpenCode rules, the Rust evaluator and `ai-gent repo` decide the same (shared fixtures, three sandboxes with an active, an expired and a partial grant); `git:workflow` has the reference

- **project:** `/guards` and the guards pane open with one read-only line for the autonomy grant, read from the main checkout (`autonomy: push pr merge issues on develop dev, until 2026-11-08 18:00 UTC (in 5h)`, `autonomy: none`, `autonomy: none lifted` for a valid file without actions, `autonomy: expired`); it shows only the actions, branches and expiry and never writes or suggests the file
- **git, cli:** `ai-gent autonomy grant` and `revoke` need a real terminal (stdin and stdout on a terminal and a controlling terminal) and exit 2 otherwise, `--yes` included, so an agent cannot run them; the git guards (shell, OpenCode, Rust) now deny `ai-gent autonomy` in any form but `show`, `status` and `--help`, in any quoting, as defence in depth (a text guard alone cannot be complete).
- **git, cli:** a grant that replaces an active one prints a notice naming the old expiry, branches and actions.
- **git, cli:** `ai-gent autonomy grant|show|revoke` write, show and remove the autonomy grant: `grant` takes `--for`/`--until`, `--actions` (aliases `mr`, `workitems`), `--branches` and `--yes`, asks on a terminal when run bare, writes the file atomically (mode 0600, git-excluded) in the form the guards read, has no default grant, refuses an expiry in the past or over 30 days and a covered `main`, `master`, `homolog` or `staging`, and says when an action lifts nothing on a platform (`merge` and `issues` are GitHub only); the `git` guard (shell, OpenCode, Rust, shared fixtures) denies an agent running `grant` or `revoke`, also through `sh -c`, `env` and the binary's full path
- **project:** the pipeline pane puts attention first (features, implemented, ready, blocked; a warning line only when a clarification, a missing or a review artifact needs a decision), lists Blockers only when something blocks (clarification, dependency, missing artifact), shows why and where in Next action with a Details toggle for a long reason, and expands the current stage's readiness and a feature's source and open clarifications from the snapshot; a stale artifact now reads `Review`, a signal from commit dates
- **agents:** `delegate` never starts another agent's CLI by hand: every dispatch goes through `ai-gent delegate run`, and a worker started by hand anyway is named in the handoff and registered or stopped (spec 041 FR-016)
- **agents:** `delegate` skill: offer other code agents (Codex first) bounded tasks, supervise them through `ai-gent delegate`, require a cross-agent review and take work back (spec 041 T020)

### Fixed

- **repo:** a GitHub or GitLab GraphQL `POST` counts as a read only when the URL has no query string and the JSON body holds nothing but `query` operations: `reporun api` and `ai-gent repo api` (and `batch` steps) lex the `query` document by the GraphQL grammar, so a mutation or subscription anywhere in it (even one `operationName` doesn't pick, and one spelled with a JSON escape such as `\u006dutation`), a missing or empty body, a batched array, invalid JSON (a number with a leading zero, nesting deeper than 200 levels), a repeated key, a character outside the grammar or several operations with nothing to pick one now need `--write`; a `?` in the path, a `--query` pair or a batch step's `query` field also makes it a write, because GitLab reads `query` and `operationName` from the URL before the body (confirmed against GitLab: a `POST` to `/api/graphql?query=<mutation>` with a harmless body ran the mutation while the old check passed it as a read); a `GET` to a GraphQL path with a `query` or `operationName` parameter is a write too. A query that mentions the word `mutation` in a string or a comment reads. Azure Boards WIQL and Jira search are unchanged, and the guards, which ask on `--write` alone, needed no change
- **git, db, secrets, repo, devcontainer, opencode:** the guard log is written only after the decision is out (the binary gives it 500 ms), only to a regular file and never through a symlink or into a FIFO, with modes 0700/0600 (a looser directory or file the user owns is tightened); a cut reads at most the file's last `maxBytes`, writes a fresh temporary file and runs under a lock (skipped when held), and replaces the file only when the copy is complete and nothing was appended meanwhile; a row appended in the instant between that check and the rename can still be lost. The binary prints and flushes the decision before it writes the row, and its lock works on Windows. A row's verb keeps a second word only when `shared/guard-words.json` lists it as a subcommand, so `pass example-entry` logs `pass`. The OpenCode plugin now puts the agent's line in its message and honors `guardUx` and `guardLog` as the other two do.
- **git, db, secrets, repo, devcontainer:** the guards speak for themselves: `ai-gent guard`, the shell logic in each `guard.sh` and the OpenCode plugin add the person's line (`systemMessage`) and, on a deny, the alternative for the agent (`additionalContext`) to their own decision, and append a verb-only row to the session's guard log, `<state dir>/ai-gent/guard-log/<session>.jsonl` (`~/.local/state` by default, `AI_GENT_GUARD_LOG_DIR` overrides; the newest 200 rows), all from one table, `shared/guard-words.json`, checked by the shared fixtures on all three (specs 015 and 024, amended 2026-11-14).
- **git, db, secrets, repo, devcontainer, project:** Claude Code no longer says "its classic.PreToolUse hook was skipped" where the built-in `cc-plugin-sec-default` plugin is seated (managed settings, Team and Enterprise orgs): the mods drop their `classic.PreToolUse` hooks and `shared/guard-ux.ts`, `db` drops its hooks module, and `/guards` and the guards pane read the guard log the guards write instead of each plugin's `guardLog` atom (specs 015 and 024, amended 2026-11-14).
- **git, devcontainer:** the update notice and the container leftovers report reach the person as the SessionStart hook's own `systemMessage` (`hooks/session-start.sh`), so no `session.append` relay is left for `cc-plugin-sec-default` to skip; `sessionToasts` and `leftoversToast` off keep the plain text for the model only (spec 017, amended 2026-11-14).
- **project:** Claude Code no longer says "project: its session.compact hook was skipped": the hand-off nudge before a compaction now fires when the person submits `/compact` (a `prompt.submit` hook) instead of from `session.compact`, which `cc-plugin-sec-default` passes over; an auto-compaction is covered by the context toast before it (spec 021 FR-008, amended 2026-11-14).
- **consistency:** `scripts/consistency.py` fails on a hooks module that hooks an event `cc-plugin-sec-default` passes over (`classic.*`, `session.compact`, `skill.prompt`, `attribution.text`, `settings.read`, the `prompt.*` parts, `session.append` without a door or on a door it skips); the `secrets` `skill.prompt` mask is the one documented exception.
- **agents:** `ai-gent delegate stop` on Windows retries a failed `taskkill` once while the track is still running, and counts a later successful kill as signalled, so a transient `taskkill` failure no longer reports `signalled: false` for a stopped track (the cause of the intermittent `stop_uses_the_pid_file` CI failure is inferred from the code, not reproduced on Windows); the stop tests print the track directory's files on failure.
- **git, cli:** the grant is written after the git exclude and removed if git still does not ignore it; protected branches are matched case-insensitively and without `origin/` or `refs/heads/`.
- **agents:** `ai-gent delegate run --agent opencode` no longer lets the child inherit the supervisor's `PWD` (the watcher sets it to the worktree for every agent) or `INIT_CWD`, `OLDPWD` and the `GIT_*` location variables, and a run whose main checkout shows a new or changed file in `git status` afterwards is `failed` with `wrote-outside-worktree` and the paths, instead of succeeding (the comparison covers new, changed and removed paths and `HEAD`, skips the run's own and other linked worktrees, is bounded by 30 s, fails closed when the status cannot be read after the run and says `guard-unavailable` when it could not be read before; an edit of the main checkout by the supervisor or a person during the run is reported too, so review the reported paths) (spec 041, the isolation defect of the first real OpenCode run). Fixed in code and proven with a stub `opencode` only: a second real run has not been done

- **git, repo:** the autonomy grant now applies inside a linked worktree: the guards (git and repo, shell, OpenCode and the Rust evaluator alike) and `reporun` uses the worktree's own grant file when it has one and otherwise the main checkout's, so a git-excluded grant no longer goes unseen from `.worktrees/` and `.claude/worktrees/`

### Changed

- **project:** the Pipeline pane lists a feature under Blockers, and counts it as blocked, only when it is still Planned (no side In progress or beyond) and a dependency is unbuilt; a started feature that waits on a dependency shows a dim `waiting` note (`waiting on 032`), is counted as `N waiting` apart from `blocked`, and never raises a blocker or an attention line. `ai-gent wt plan` and Next action are unchanged

- **agents:** `agents:delegate` gains `references/rules.md`, eleven rules from the recorded delegated units: security-shaped work stays with the supervisor, briefs carry the defect-class lines and a per-item parity list, every unit is reviewed by another agent, one builder fix round, `cargo test` plus a Windows-aware check before the PR, and a per-run record (spec 041 T030)

## 2.27.0 — 2026-11-01

### Added

- **project:** always draw the Details button, with the model and effort at its right

### Changed

- **frontend:** split the visual-direction reference and trim it to the core

## 2.26.0 — 2026-11-01

### Added

- **install:** pin on an explicit VERSION and list install.sh in SHA256SUMS
- **install:** ship a release package and make it the default install

## 2.25.0 — 2026-11-01

### Added

- **project:** show the pipeline poll interval with a timer glyph instead of the word every

### Fixed

- cite no URL from memory when offline, and run evals for plugins with dependencies

## 2.24.0 — 2026-11-01

### Added

- **project:** show not-applicable artifacts and chain the stage strip in the pipeline pane
- **qa:** research k6 limits, test tooling and mutation tools
- **devsecops:** research action pins, scanner versions, provider limits and platform parity
- **agents:** add a research card for the scout role in orchestrate
- **devcontainer:** research base images and proxy semantics in setup and proxy
- **backend:** research dependency advisories and compliance categories in build and domain
- **frontend:** research accessibility law, library versions and framework APIs in uiux, spec, build and tui
- **project:** research standards, framework status and third-party docs in spec, refactor, introspec, survey, docs and pitch
- **security:** research advisories and techniques in red and blue, only after a scope record
- **devcontainer:** research sandboxes, image versions and licences in infra
- **backend:** research vendor limits and standards when specifying the contract
- **project:** research EOL, advisories and migration paths in retrofit and evidence for architecture decisions
- **project:** add critique rounds to init with a Challenges and decisions section
- **agents:** add report --summary and --top, idle cache rebuild hint, model id in history and a measured Sonnet starting table
- add a --quiet flag to scripts/check.sh that prints only failures and the final line
- **project:** research the web in init, with shared research method and cited sources
- **project:** show the account's usage limits beside the context meter
- **project:** show the context meter as an icon, a bar and the percent only

### Changed

- **skills:** read the pipeline digest first in stage consumers
- **shared:** add a pipeline digest and a check that derives it from the contract
- **agents:** trim the orchestrate and parallel descriptions
- trim the longest skill descriptions
- point the cost-recording and CI-watch paragraphs at the shared references
- move rarely needed detail of seven heavy skills into references
- **git:** move branch, landing and tag detail of git:workflow into references

## 2.23.0 — 2026-10-31

### Added

- **Burn rate and cap ETAs in the token status line** (`plugins/agents/hooks/token*.ts`, spec `specs/018-token-burn-rate`). `session left 3.10M (~2h10m)` and a toast when a cap's ETA crosses a threshold; `rate_window_minutes` in `budget.yaml`.
- **A card's used against projected tokens, toasted when it lands** (spec `specs/019-card-cost-on-landing`), **`/cards-pane`** (a timeline of the ledger's cards, `specs/020-card-timeline-pane`) and **`/worktree-board`** (one row per worktree with ahead/behind, dirty, PR and CI, `specs/022-worktree-board`) in `agents`.
- **A hand-off nudge** (`plugins/project/hooks/handoff*.ts`, spec `specs/021-handoff-nudge`): a toast when the context window or a usage cap runs low, pointing at `project:checkpoint`; `handoffNudgeContextPercent` (80) and `handoffNudgeCapPercent` (10).
- **A next-stage toast** after a pipeline artifact is written (spec `specs/027-next-stage-prompt`).
- **A CI watch band** in `repo` (spec `specs/023-ci-watch-band`): the pushed commit's runs on GitHub with a mark each, bounded back-off, a toast per failing run; read only.
- **A container and disk band and `/containers`** in `devcontainer` (spec `specs/025-container-disk-band`), from `leftovers.sh --json`; **a release readiness band** in `git` on `dev` and `main` (spec `specs/028-release-readiness-band`), from `release.py --dry-run --json`.
- **Band priority** (spec `specs/030-band-priority`): at most `bandCap` (2) bands above the prompt, by declared priority, in `project`, `git`, `repo` and `devcontainer`, with `+N more band (/bands)`; holds are never hidden.
- **A Workspace line above the prompt** (spec `specs/031-session-chrome`) that folds the quiet bands (passing CI, the next release, container leftovers, a branch behind its remote) into one line with a Details button; holds, failed CI and low disk keep their own bands. **A context meter** on the prompt's hint line, on by default (`contextMeter`), read once per turn from `$.session.usage().context.percent` with the hand-off threshold deciding `approaching` and `critical`.
- **A guard log** (spec `specs/024-guard-log`): each guard plugin keeps a bounded, verb-only `guardLog`; `/guards` and `/guards-pane` in `project` list recent denies and asks as counts.
- **Warnings about credentials in tool results** (spec `specs/026-output-secret-warning`): a toast when a result holds a credential, and for `Bash` and `WebFetch` the credential is replaced in what Claude reads; fails open; `secretOutputWarning`, `secretOutputRedact`, `secretOutputTools`.
- **`--json` output** for `token_report.py tasks --dry-run`, `leftovers.sh`, and `release.py` and `release-single.py --dry-run`.

### Changed

- **The pipeline pane draws a dashboard** (spec `specs/029-pipeline-pane-redesign`): summary line, artifacts table, stage strip, an implementation bar that fills the pane, a width-aware feature matrix, a collapsed-by-default Features section, open items and the next action with its command. `pipelineLayout: compact` keeps the old view.

### Not built

- Agent activity and the auto-mode row cannot be restyled from a hook, and the meter carries its level in words and glyphs rather than colour (engine limits, see `specs/031-session-chrome/spec.md`); the guard log's transcript script (`specs/024-guard-log`, story 3).

## 2.22.0 — 2026-10-29

### Added

- **A Claude Code mod that masks pasted secrets** (`plugins/secrets/hooks/register.tsx`, spec `specs/016-secret-mask`). A credential pasted into a prompt, a slash command's arguments or a skill's body is replaced (`<token>`, `<redacted>`, `<private key>`) before it is recorded in the transcript or sent to the model, and a toast names the kind and the `pass insert ai-gent/<area>/<name>` to run instead. It never shows or logs the value. If masking itself fails, a prompt that looks like it holds a credential is held back and anything else goes through. A skill's written body gets only the keys, tokens and URL passwords, so documentation stays whole. Turn it off with `secretMask`, or just the `NAME=value` rule with `maskAssignments`, in `/config`. It works only in Claude Code, and `shared/secrets.md` and the `secrets` guard stay the contract.

- **A Claude Code pipeline pane** (`plugins/project/hooks/pipeline*.ts`, spec `specs/013-pipeline-pane`). `/pipeline-pane` opens a pane that keeps `project:status`'s snapshot on screen: the artifacts of `shared/pipeline.md` as present, missing or stale (compared by their last commit date), each feature's frontend, backend and QA status, the open `[NEEDS CLARIFICATION]`, `[UPSTREAM GAP]` and `[ASSUMPTION]` markers with `file:line`, and a hint at the next stage by `project:status`'s rules 1 to 3, with a button that puts `/project:status` in the prompt without sending it. It reads `specs/README.md` as `specsync.py` and `wt.py` do (a test runs both scripts on the same fixture), redraws when a file changes or an Edit or Write lands under `docs/product/` or `specs/`, and spawns nothing while idle. It opens by itself when `specs/README.md` exists and the surface can dock a pane. Turn it off, or set the refresh interval, with `pipelinePane` and `pipelinePollSeconds` in `/config`. The command is `/pipeline-pane` because `/pipeline` is also the short name of `devsecops:pipeline`. `scripts/consistency.py` checks the pane's artifact paths against `shared/pipeline.md`.

- **Plainer guard decisions in Claude Code** (`shared/guard-ux.ts`, copied into the `git`, `db`, `secrets`, `repo` and `devcontainer` plugins' `hooks/`; spec `specs/015-guard-ux`). When a guard denies, a toast says what the command would do and what to do instead, and the agent gets one line of context with the alternative; its reason is unchanged. When a guard asks, the question is fuller (for example "This publishes commits to the remote. Allow only if you asked for this push.") with the guard's reason verbatim beneath. `hooks/guard.sh` still decides: the mod acts only on a result that carries its own guard's marker, never allows, and never turns a deny into an ask or the reverse (tests check this for every entry). `scripts/consistency.py` fails if a guard has a reason with no entry or a copy differs from the shared file; `opencode/guard/rules.mjs` was not used, to keep a single decision path. Turn it off per plugin with `guardUx` in `/config`.

- **Repo hygiene in Claude Code** (`plugins/git/hooks/hygiene*.ts`, `plugins/devcontainer/hooks/leftovers.ts`, spec `specs/017-repo-hygiene`). A band above the prompt says when local `main` or `dev` lag their remote-tracking branches, naming the release (`chore(release): 2.21.0` and its merge back into `dev`) and `git pull --ff-only`, or that a branch has diverged and `git:workflow` applies instead. It reads only what the last fetch left, says how old that is, and never fetches, pulls, commits or tags; it reads again after a command that moves refs and after a turn. The update notice that `update-check.sh` prints at session start, and the report `leftovers.sh` prints, which only the model saw, are shown once as a toast, in the scripts' own words. `/release-preview` prints `scripts/release.py --dry-run` (and "no release needed" for exit 3). Options in `/config`: `hygieneBand`, `sessionToasts`, `releasePreview`, `leftoversToast`. `scripts/consistency.py` fails if the release job's commit subjects stop matching what the band recognizes. The checkpoint band now composes with the band beneath it, so both show.

- **Token status in Claude Code** (`plugins/agents/hooks/token*.ts`, spec `specs/014-token-status`). During an `agents:orchestrate` run the status line shows the cards in flight with their Tokens cell and what the session and week caps leave, with a `⚠ shrink` or `⚠ stop` mark; a toast says when the wave stops fitting the budget (a stop also notifies) or a card passes its projection, once each; `/tokens` prints the full `token_report.py budget` text. It reads `.ai-gent/orchestrate-status.md` and runs `token_report.py budget` only (never `tasks`, which writes), reads again after a turn at most every `tokenRefreshSeconds` (120 s), and reads in the background so the session starts at once. `token_report.py budget --json` prints the verdict, caps, cards and batches as one JSON object; the text output is unchanged. Options in `/config`: `tokenStatus`, `tokenRefreshSeconds`.

### Changed

- **`agents:orchestrate`'s ledger has fixed columns.** The card table has a `Card` column (the id in backticks) and a `State` column holding exactly one of `queued`, `running`, `review` or `landed`; anything else goes in other columns. Tools read those words: the token status counts `queued`, `running` and `review` as in flight.
- **`project:recap` and the mod read one list of credential patterns.** `shared/secret-patterns.json` replaces `SECRET_PATTERNS` in `sessions.py`; the redaction output is unchanged, and the token pattern is split by kind. `shared/secret-cases.json` holds the cases both sides are tested with. A mod's tests can import only code files, so `scripts/consistency.py` keeps `plugins/secrets/hooks/secret-data.ts` equal to the two JSON files (`--sync-secret-data` rewrites it).

## 2.21.0 — 2026-10-28

### Added

- **The first Claude Code mod: checkpoint holds in the session** (`plugins/project/hooks/register.tsx`, spec `specs/012-checkpoint-band`). While `.ai-gent/checkpoint.md` lists holds, a band above the prompt shows them, and says when the file is older than the last commit. A `git push`, `git merge`, `git tag <name>`, `gh pr merge` or `gh release create` first asks you, naming the holds. Stop refuses the command and tells the agent to check with you. This works only in Claude Code; the other agents still read the holds through `project:recap`. Turn either part off in `/config` (`holdsBand`, `holdsGate`). `scripts/check.sh` runs `claude plugin test` for each plugin with a hooks module, and CI's Claude Code is pinned to 2.1.312.

## 2.20.0 — 2026-10-27

### Added

- **`project:checkpoint`** (`plugins/project/skills/checkpoint`, `scripts/checkpoint.py`) keeps a hand-off file for long or multi-repository work. It writes `.ai-gent/checkpoint.md`, kept out of git through `.git/info/exclude`. The file holds the user's open requests and standing rules verbatim, what is on hold, each repository's state and the next steps. It is rewritten whole at each milestone, so another account, tool or session resumes exactly there. `checkpoint.py init|show|stamp` creates the skeleton, shows the file with staleness warnings and refreshes its timestamp.

### Changed

- **`project:recap` reads the checkpoint first**, then reads the sessions of every local Claude Code account. `sessions.py` now scans `~/.claude*`, and the folders next to `CLAUDE_CONFIG_DIR`. A session cut short by a usage limit is therefore found from the account that continues it. `list` marks sessions that belong to another account, and when a session was resumed on another account the newest copy wins.
- **ai-gent's own release merges the release back into `dev`.** `release.yml` does this, as `shared/release-platforms.md` already asks of every project. Here `dev` requires pull requests, and on a repository owned by a personal account `github-actions` can't bypass that, so the step warns with the command to run by hand. `shared/release-platforms.md` now names that limit and the alternatives: a deploy key or an owned GitHub App.

## 2.19.0 — 2026-10-27

### Changed

- **Automatic release is the default for every project** (`devsecops`, `git`;
  `shared/releasing.md`, new `shared/release-platforms.md` and
  `shared/release-single.py`) — `devsecops:pipeline` now gives each new
  project a `scripts/release.py` (a single-version template that finds
  `pyproject.toml`, `package.json`, `Cargo.toml` or `VERSION`, or
  ai-gent's own script for several versioned packages), a `CHANGELOG.md`
  with `## Unreleased` and a release job on pushes to the default branch.
  The commits since the last tag decide the bump. `release-platforms.md`
  renders the job for GitHub Actions, Azure Pipelines, GitLab CI,
  Bitbucket Pipelines, Forgejo/Gitea Actions and Jenkins, and for each
  says how it pushes with the CI identity, its loop guard (never `[skip
  ci]`, which would skip the tag's pipeline), whether the tag it pushes
  starts the tag pipeline, and the one-time permissions a human grants. A
  manual `scripts/release.sh` stays as the fallback when CI cannot push.
  After tagging, the job merges the release commit back into the
  integration branch (`dev`/`develop`); a conflict or refused push warns
  with the manual command and does not fail the release.
  `devsecops:migrate` carries the release job across platforms,
  `git:workflow` says the pipeline cuts releases and nobody tags by hand,
  and every platform file points at the new reference.

## 2.18.0 — 2026-10-25

### Added

- **Token tracking and budget-awareness** (`agents`, Claude Code only;
  `shared/token-tracking.md`) — `token_report.py` now counts billable tokens
  (uncached input + cache writes + output; cache reads reported, not
  counted) and: `tasks` attributes each subagent to its card and task ids
  and writes `· Tokens: projected ~420k | used 391k` on the task lines, a
  Tokens block with the coordinator's share (split by landing window) in
  `tracker.md`, a Tokens column in the orchestration ledger and one record
  per card in `docs/product/token-history.jsonl` (idempotent; unattributable
  usage is reported, not guessed; resumed agents count once); `estimate`
  projects a planned card by weighted nearest neighbours over tags
  (`shared/token-tags.json`: kind, layer, surface, lang, stack, novelty,
  verification, size) with back-off, a learned model/role factor and bias
  correction, falling back to a starting table calibrated on rstory;
  `index` builds `~/.ai-gent/token-history.jsonl` across repos; `seed`
  backfills it from past sessions (read-only, low-confidence tags); `budget`
  checks a wave against `.ai-gent/budget.yaml` (proceed, shrink or stop),
  packs it into batches within `max_agents` (default 2) and `max_opus`
  (default 1), and adds event risk for resumes, fix rounds and flake hunts,
  which are kept out of the task cost the estimates learn from. The report
  heading no longer names a project, and `agents:orchestrate`'s promised
  `tasks --specs-dir specs` is real.
- **Cards carry `Tags:` and `Tokens: projected`**; `scripts/consistency.py`
  fails a `cards.md` card without them or with other than one value per
  facet. `agents:orchestrate`, `agents:parallel`, `backend:build`,
  `frontend:build`, `qa:e2e`, `qa:load`, `project:spec` and `project:status`
  use them.
- **Container cleanup by label** (`shared/containers.md` §9a) — images,
  volumes and containers a project creates carry
  `me.lucasvmigotto.ai-gent.project` (and `.worktree` per worktree); the
  `image` recipe drops the project's own dangling images, and a scaffolded
  `clean` recipe removes this worktree's containers and volumes by label
  and ID. Nothing prunes.
- **`wt.py` disk check and cleanup** (`agents:parallel`,
  `agents:orchestrate`) — `add` refuses a track when the container store
  would drop below the floor (20 GB or 10 % of the disk, whichever is
  larger, at `volume_estimate_gb` 10 per track; `.ai-gent/parallel.yaml`)
  or `max_volumes` tracks already hold one; `remove` removes the landed or
  abandoned track's labelled and compose containers and volumes and checks
  the count dropped; `baseline`, `resources` (report only) and `finish`
  (the project's dangling images and the buildah working containers new
  since the baseline, never while an image build runs).
- **`containers` guard** (`plugins/devcontainer/hooks/guard.sh`, ported to
  the OpenCode guard) — denies any engine `prune`, `-a`/`--all` removals
  and removals fed by an unfiltered listing.
- **Leftovers report at session start** (devcontainer plugin) — dangling
  images, orphaned worktree volumes, buildah working containers and a low
  disk, reported, never removed.

### Deprecated

- `token_report.py tasks` still writes `specs/<feature>/tokens.md` and the
  roll-up's Unmapped section (`--no-legacy` turns them off), and `estimate`
  still falls back to the roll-up's average (`--rollup`, `--label`) when
  there is no history. The tags, `tracker.md` and `token-history.jsonl`
  replace them; both legacy outputs go in a later major.

### Changed

- On Claude Code the default concurrency is 2 subagents and 1 on Opus
  (`.ai-gent/budget.yaml`'s `max_agents` and `max_opus`).
- Builder cards forbid extra image tags, own volumes and prunes; a
  Containerfile is a hot spot with one owning track per wave.
- `devcontainer:workflow` removes the project's dangling images after a
  tools-image rebuild and allows §9a's label-scoped removals without
  asking; `backend:build`, `frontend:build`, `qa:e2e` and `qa:load` end
  with `clean` and report what's left.
- `scripts/consistency.py` checks that skills creating container resources
  say how they go, and that no prune is taught.
- `scripts/test-dbrun-engines.py` verifies each engine's teardown and warns
  before pulling its images onto a nearly full store.

## 2.17.0 — 2026-10-22

### Added

- **Antigravity support**, in place of Gemini CLI — `setup.sh` installs
  entries at `~/.gemini/config/skills` (Antigravity's own native Agent
  Skills location, not the shared `~/.agents/skills` directory), detected
  by the `agy` CLI or `~/.gemini/config`.

### Removed

- **Gemini CLI support** — dropped from `setup.sh`'s agent registry.

## 2.16.1 — 2026-10-21

### Added

- **No agent attribution on issues, pull requests or comments** — the
  same rule `git:workflow` already enforced for commits
  (`Co-Authored-By`, a "generated with" signature) now applies there
  too: the `git` guard denies a `gh issue`/`gh pr` call carrying one, and
  the `repo` guard denies a `reporun --write` call carrying one, instead
  of only asking to confirm it.

## 2.16.0 — 2026-10-20

### Added

- **Budget-aware dispatch pacing for `agents:orchestrate` and
  `agents:parallel`** — `token_report.py estimate` reads a project's
  own `docs/product/token-usage.md` for the average cost of past cards
  sharing a role (`agent-roles.md`'s default mapping: thinker=opus,
  builder=sonnet, scout=haiku) or label, or says plainly there's no
  history yet rather than fabricate a number. Before dispatching a new
  wave or track, both skills now weigh the remaining budget — Claude
  Code's ambient `<total_tokens>` reminder, not something fetched on
  demand — against that estimate, and say the call out loud: proceed,
  shrink the wave, or stop and ask.

## 2.15.0 — 2026-10-20

### Added

- **A dot-directory convention for CI/CD config on Azure Pipelines,
  GitLab CI/CD and Jenkins** — `.azure/azure-pipelines.yaml` (templates
  under `.azure/templates/`), `.gitlab/gitlab-ci.yaml` and
  `.jenkins/Jenkinsfile`, matching GitHub Actions' and Forgejo/Gitea's
  native `.github/`/`.forgejo/` layout. Each needs the path set outside
  the repo (the pipeline's YAML file path, the project's CI/CD
  configuration file path, the job's Script Path) since none of the
  three platforms infers it from the file's location alone; an existing
  pipeline at its platform's default root path is updated in place, not
  moved, unless asked. Bitbucket Cloud is excluded — it hardcodes
  `bitbucket-pipelines.yml` at the root with no override.
- **Token-awareness for `agents:orchestrate` and `agents:parallel`**
  (`plugins/agents/scripts/token_report.py`, Claude Code only): at
  hand-off, links each dispatched card's real API token cost (deduped
  by message id) to the Spec Kit task ids its dispatch description
  names, writing `specs/<feature>/tokens.md` — a record file beside
  `tasks.md`, never written into it — plus a project-wide roll-up at
  `docs/product/token-usage.md`. Both land inside the project being
  measured, never in ai-gent. A card naming no task id is flagged in
  the roll-up's Unmapped section instead of silently dropped.

## 2.14.0 — 2026-10-19

### Added

- **A shared language policy** (`shared/language-policy.md`, pipeline
  rule 12): code, comments, commit messages and log messages are always
  English; the interface's own language is inferred from what's given
  and confirmed with the user before `frontend:build` writes it into a
  locale file; the pipeline's own documents (brief, architecture, specs,
  the docs site, the README) default to en-US, or write entirely in the
  interface's confirmed primary language.
- **Personal and unrelated content is filtered out of handed-in
  specs and references** (`shared/intake-filter.md`, wired into
  `project:init` and `frontend:uiux`): every passage is classified as
  product signal (kept), indirect signal (distilled to the implied
  requirement, the personal or unrelated wrapper dropped) or noise
  (dropped entirely, never written anywhere). A sample value that looks
  like PII is kept only if it's a recognized placeholder; anything else
  is treated as real and abstracted. A confirmation summary — counts and
  category labels only, never the removed content — is shown before
  writing.
- **A new repository is private and all rights reserved by default.**
  `git:workflow` adds no `LICENSE` file unless the user names one, and
  never assumes an open-source license; the docs site's footer shows
  "All rights reserved" instead when none exists. Open-sourcing the work
  is still named as a genuine option when licensing comes up.

### Fixed

- **A GitHub promotion under 4 commits no longer gets an unnecessary
  merge commit.** GitHub's PR merge API has no fast-forward method, so
  the old rule forced a merge commit for every promotion regardless of
  count; it now lands by a direct fast-forward push once checks and
  review pass, verified to actually close the PR.
- **A local-merge remote branch delete now prunes the stale
  remote-tracking ref** (`git fetch --prune`), matching the PR-based
  landing path, which already did this.

## 2.13.0 — 2026-10-19

### Added

- **The `security` plugin**: red, blue and purple team security testing
  across applications, infrastructure and AI/LLM systems.
  - `security:scope` records the authorization, targets, window and
    allowed techniques before any offensive work runs — the project's
    own local environment by default, a remote or shared target only
    with the user's documented authorization.
  - `security:red` simulates an attacker (OWASP ASVS/Top 10 for
    applications, cloud/IaC misconfigurations for infrastructure, the
    OWASP LLM Top 10 and MITRE ATLAS for AI/LLM systems) into
    severity-ranked findings with fixes.
  - `security:blue` designs detection and defense for those findings, or
    a system on its own, mapped to MITRE ATT&CK/ATLAS, with hardening
    baselines and incident runbooks.
  - `security:purple` pairs each red finding with its blue control and
    retests it, closing the loop with a coverage matrix.

## 2.12.0 — 2026-10-18

### Added

- **Forgejo, Gitea and Codeberg in the `repo` plugin.** `reporun` reaches
  them through the REST API (`/api/v1`, `Authorization: token`), with the
  token in `ai-gent/forgejo/pat`; the host is read from the remote when it
  names `forgejo`, `gitea` or `codeberg.org`. Platform notes in
  `references/platforms/forgejo.md`.
- **`scripts/run-evals.py`**: runs the trigger or behavior eval suites,
  prints a table and records the scores and cost in
  `docs/product/evals.md`. Four behavior cases come with it (git merge
  counts, secrets never read, db through dbrun).
- **Verified for tooling.** A feature without a UI is Verified when its
  integration suites run in CI (a scheduled run counts) and pass
  (pipeline rule 6, `project:status`). dbrun is the first.
- **`scripts/test-reporun-github.py`**: reporun end to end against a
  throwaway private GitHub repository.
- **Tests for the installer's agent picker** (a fake `fzf` and the numbered
  prompt; `AI_GENT_NO_FZF=1` asks with the numbered prompt even when fzf is
  installed) and for the Markdown pages keeping every section of their HTML
  pages.

### Changed

- **Slimmer skill bodies.** `devcontainer:setup`, `:infra`, `:workflow` and
  `project:docs` keep their rules and decisions; worked detail, catalogs
  and checklists moved to `references/` with pointers.
- Pipeline rules 7, 8 and 10 state the obligation and point to
  `git:workflow`, `devsecops:watch` and `repo:sync` for the detail.

## 2.11.1 — 2026-10-18

### Fixed

- **ci:** the scheduled engine suite runs on docker

## 2.11.0 — 2026-10-18

### Added

- **macOS support in the installer.** `setup.sh` hands over to bash 4+
  (Homebrew's) when macOS's bash 3.2 runs it, or says how to install one;
  the GNU-only calls are replaced, and a `macos` CI job runs the installer
  tests under the system bash.
- **A weekly scheduled run**: the full checks, dbrun against the five real
  database engines and the live docs site in a browser. A failure in it, in
  `release` or in the docs deploy opens (or updates) one `CI failing:`
  issue labelled `ci-failure`.
- **The docs site's SBOM is built by CI**, and Dependabot also updates its
  Bun dependencies.
- **Consistency checks in `check.sh`**: a skill's *italic section*
  references must exist, retired phrasings and hardcoded counts can't come
  back, and the skill descriptions' total size has a ceiling.
- **Troubleshooting on the install page** (and its Markdown twin): skills
  not showing up, the wrong agents installed, opencode not set up, guard
  prompts, updating, and something in setup's way — each with the
  command that fixes it.

### Fixed

- **Uninstalling one agent keeps the shared `~/.agents/skills` entries**
  while another remembered agent (Codex, Cursor, Gemini, Copilot, Amp)
  still uses them; `setup.sh --target` with no value is refused instead of
  exiting silently.
- **dbrun's client image and database drivers are pinned**: the `uv` image
  by digest, and psycopg, PyMySQL, pymssql and oracledb to exact versions.
- **Docs CI no longer shows a false "cancelled" run on every release**: the
  push's verify and the post-release deploy have separate concurrency groups.
- **The docs deploy no longer has a 404 window, nor a false green.** New
  hashed assets upload first and the old ones are pruned last, after
  `index.html` points at the new ones; missing R2 credentials fail the run
  instead of skipping the deploy.
- **The skip link works under hash routing.** It's a button that moves
  focus to the content, instead of a `#main` link that routed to the
  not-found page.

## 2.10.1 — 2026-10-18

### Changed

- **`git:workflow`, rewritten lean.** The body is less than half its size
  (23 KB → 11 KB); getting `dev` ready, landing locally and history
  rewriting moved to references read only when needed. One permission
  table — a one-off request, an approved workflow, an autonomous run —
  replaces the exceptions nested inside the *never* rules, which now hold
  only true nevers. One *Landing* section covers both paths, through the
  platform (PRs, in remote mode) or locally, with the merge style,
  promotions (a merge commit on GitHub), conflicts and cleanup. Fixed
  along the way: `git branch -D` after a rebase merge, pulling the parent
  right after your own landing (routine, fast-forward only), tracked
  specs' refs without asking, and a description that now names PRs and
  promotions. Commit bodies stay as the rule always said: none, or a
  short bullet list.

### Fixed

- **reporun let some CLI writes run as reads.** It looked for a read verb
  anywhere among a command's first words, so `gh label create status` or
  `gh issue edit 12 view` ran without `--write` and without the guard's
  question. It now takes the verb from its place in each CLI's command
  (`gh`/`glab`/`jira`: the second word; `az`: the last before options).
- **`wt.py` (agents:parallel) in worktrees and after rebase merges.**
  `plan` reads the `specs/` of the worktree it runs in, not the main
  checkout's; port offsets are recorded (`.worktrees/.ports.json`) so a new
  track never takes a live one's; and `remove` recognizes a branch the
  platform merged by rebase (`git cherry`) instead of calling it unlanded.
- **reporun batches no longer choke on text that quotes their syntax.**
  Only the batch's own step names are references: a `{{…}}` in an issue
  body (documentation quoting the placeholder syntax, say) stays as
  written instead of stopping the batch.
- **The docs site's Markdown pages match the HTML ones.** The Reference
  page lists all nine contracts; Install and Contribute carry every
  section, the plugin versions table included.
- Docs CI pins its actions by SHA and Bun to an exact version, like the
  other workflows; the brief and UX vision catch up with the site
  (generated counts, English only, the Flow page).

## 2.10.0 — 2026-10-18

### Added

- **README conventions with GitHub alerts by default (pipeline rule
  11).** A new shared reference, `readme.md`, sets how the READMEs a
  stage writes read: the sections in order (what it is, quick start,
  usage, development, configuration by name, links, license) and GitHub
  alerts for anything a reader must not miss — `[!NOTE]` for context,
  `[!TIP]` for a better way, `[!IMPORTANT]` for what's required,
  `[!WARNING]` for risks, `[!CAUTION]` for what an action can destroy —
  picked by consequence and used sparingly. `devcontainer:setup`,
  `devcontainer:infra`, `qa:load` and `project:docs` point to it, and a
  README is updated in the same change that alters how the project runs.

## 2.9.0 — 2026-10-18

### Changed

- **Remote mode: work lands through pull requests, and specs go on the
  tracker, whenever the platform is reachable.** When `reporun detect`
  finds the code platform's CLI signed in or its token in pass — and the
  user hasn't said merges are local — every merge into a long-lived
  branch (work into `dev`, each promotion up to `main`) is a PR the agent
  opens and merges on the platform: same ask (or the run's up-front
  permission), the same count rule mapped to each platform (merge commit
  from 4 commits, rebase/fast-forward under 4), required checks and
  reviews respected, never self-approved, the source branch deleted on
  both sides. `repo:pr`'s new `landing.md` has the flow; `git:workflow`,
  pipeline rule 7 and `agents:parallel` follow it. `repo:sync` runs by
  default in remote mode once a feature has its tasks (pipeline rule 10).
- **CI for pull requests, and failures as issues.** `devsecops:pipeline`
  triggers the PR pipeline on PRs into every long-lived branch, with
  stable job names to mark as required checks (with the user's
  go-ahead), and ends scheduled and main/release runs with a failure job
  that opens or updates one issue per workflow (new
  `failure-issues.md`, with a GitHub Actions example). `devsecops:watch`
  hands back an `issue` for a red run the loop won't fix — flaky, runner,
  outage, already red, or still red after three rounds — and the stage
  files it through `repo:issues`.
- **Four questions per prompt, not five (pipeline rule 2).** Claude
  Code's question tool takes at most four at once, so the limit matches
  it; the rounds still go on until nothing is open.

## 2.8.0 — 2026-10-17

### Changed

- **Ask first, five at a time, as choices, until nothing is open (pipeline rule 2).**
  The stages that shape the product — `project:init`,
  `project:architecture`, `frontend:uiux`, `backend:domain`,
  `project:spec`'s clarify step and `qa:strategy` — ask their questions
  before writing, also when the user gave permission to run the project on
  its own: that permission covers doing the work, not deciding the
  product. At most five questions per prompt but no limit on rounds:
  each round builds on the answers so far, each question with 2–4 options
  and a recommendation (free text only when choices can't be listed),
  until nothing that changes the output is open. When the user declines
  to answer, the agent decides and records it as
  `[DECIDED: … — delegated by the user]`, listed in the handoff. Once the
  specs are clarified, the build stages run without new questions. Spec
  Kit's clarify is re-run until every marker is answered or delegated.

## 2.7.0 — 2026-10-17

### Added

- **Docs site 1.0.0: the autonomous flow.** A new page, *Flow*
  (`#/use/flow`, in the nav and on the landing page), shows the whole
  loop from an idea to a released, documented product — start, design,
  specify, track, develop in parallel (orchestrate, compact:code, the
  build stages, containers), land, watch CI with its fix loop, verify,
  close, release, document — with every skill linked, what asks you,
  what an up-front permission covers, and the skills alongside every
  step. It's plain HTML and CSS (no diagram library) with Lucide icons
  for each step, follows the theme, reads at phone width, and is in
  `llms.txt` too. The landing page keeps two actions — install, and the
  flow — and the README gains the same flow as a Mermaid diagram.

## 2.6.0 — 2026-10-17

### Added

- **`agents:parallel`, a new skill: parallel development in worktrees.**
  It runs several features, or a feature's frontend, backend and QA
  tracks, at the same time — each on its own branch in a git worktree
  under `.worktrees/`, kept out of git through `.git/info/exclude` — only
  where `specs/README.md`'s dependencies and file ownership make it safe:
  hot spots (lockfiles, migrations, the contract, the changelog, status
  columns) get one owner. Each track has its own compose project and port
  offset, runs its stage skill (or `agents:orchestrate`) from a card, and
  commits on its branch; branches land on `dev` one at a time in
  dependency order, with the checks run after each, conflicts handed back
  to the track, and merges asked first. `scripts/wt.py` does the
  mechanics: `plan` (features ready to start), `add`, `list` and
  `remove` (only a merged, clean worktree). At most 3 tracks by default.

## 2.5.0 — 2026-10-17

### Added

- **TOML profiles with families (`db`).** `connections.toml` is read
  before `connections.env`: `[defaults]`, `[families.<name>]` and
  `[profiles.<NAME>]`, where a profile's keys win over its family's,
  which win over the defaults. A family carries one password for every
  profile on one account (`password = "pass:…"`, or the entry
  `ai-gent/db/<family>`). Unknown tables and keys are errors that name the
  key, never a value or the path; `AI_GENT_DB_CONNECTIONS` names one file
  instead. It needs Python 3.11+ (`tomllib`), no extra package.
  `dbrun profiles --export-env --out FILE` writes the profiles as a `.env`
  for tools that read only that, with passwords as `pass:` references.
- **Oracle SID (`db`).** A profile without a service name can give `SID`;
  `dbrun` connects with a descriptor, since Easy Connect can't name a SID.
  Before connecting, it names the keys a profile is missing.
- **`dbrun secrets migrate --all`.** Every plain password in the `.env`
  file goes into pass and its line is replaced in place by the
  reference — one entry per shared account, else one per profile —
  reporting names and counts only, and flagging a password reused by
  different accounts.
- **A new repository starts with one README line (`git:workflow`,
  `project:init`).** The first commit is a single-line `README.md`
  (`# <Project name>`) committed alone as `chore: initial commit`; `dev`
  (or `develop`) branches from it and all work goes on branches off that.
  A spec, requirements file or references the user handed in are inputs,
  never committed unless the user says so.

### Fixed

- **The db guard blocked text that merely named the credentials file.**
  It now denies only a tool or command whose target is the file (`.env`
  or `.toml`), its directory or its variables — not a document or commit
  message that names it, nor an `.example` file — in Claude Code and the
  OpenCode guard alike.

## 2.4.0 — 2026-10-16

### Changed

- **`devsecops:watch` runs on the small model, in its own context.** In
  Claude Code it's forked onto Haiku (`model: haiku`, `context: fork`),
  with its read-only `gh run` and `git` commands pre-approved: waiting
  costs nothing, reading results and classifying a failure is triage, and
  the session gets back only the report. It never edits, pushes, re-runs
  or cancels from there; its report ends with `Hand back` — `none`, or
  `fix needed` with the failing job, log lines and likely file — and the
  stage that pushed keeps the fix on its own model (pipeline rule 8).
- **Roles for skills, across agents.** `shared/agent-roles.md` gains a
  table of the skills that always run as a role, and how each agent gets
  the same, Claude Code as the reference: opencode commands
  (`subtask: true`, and the model from `AI_GENT_OPENCODE_MODEL_SMALL`,
  written by `setup.sh`), Codex custom agents, Cursor, Gemini CLI and Kiro
  subagents, Copilot prompt files, Amp's built-in subagents, Windsurf
  (the session's model). Committing, merging and pushing stay with the
  stage doing the work.

## 2.3.1 — 2026-10-16

### Fixed

- **db:** reach local databases in podman-compose pods

## 2.3.0 — 2026-10-16

### Added

- **A `secrets` plugin: credentials in pass, never in the agent's reach.**
  `shared/secrets.md` sets the rules for every secret ai-gent uses: pass
  (the standard Unix password manager) first, under
  `ai-gent/<area>/<name>` (`AI_GENT_PASS_PREFIX` replaces `ai-gent`); a
  plain-text file only as the last resort; only the runner that needs a
  secret decrypts it, when it uses it, and redacts it everywhere. The new
  skill `secrets:pass` checks pass and gpg-agent are ready, lists entries
  by name, gives the exact `pass insert` to run in your own terminal, and
  moves plain-text secrets into pass.
- **A `repo` plugin: issues, work items and pull requests on GitHub,
  Azure DevOps, GitLab, Bitbucket and Jira.** Its runner, `reporun`, uses
  the platform's own CLI when it's installed (`gh`, `az` with the
  `azure-devops` extension, `glab`, `jira`) and the REST API otherwise
  (always for Bitbucket), with the token from pass
  (`ai-gent/github/pat`, `ai-gent/azure-devops/pat`, `ai-gent/gitlab/pat`,
  `ai-gent/bitbucket/token`, `ai-gent/jira/token`) handed to that one
  process or built into the auth header, never on a command line, and
  redacted from all output. `reporun detect` reads the platform and
  coordinates from the git remote (GitHub and Enterprise, `dev.azure.com`,
  `visualstudio.com` and SSH, gitlab.com and self-managed, Bitbucket
  Cloud) and says which CLI and token are there. Reads run freely; every
  change needs `--write`, and unknown commands count as changes. It
  refuses CLI commands that print a token or run arbitrary code
  (`gh auth`, `alias`, `extension`, `--debug`, …) and any URL off the
  platform's API host. Non-secret settings live in git config
  (`ai-gent.jira.url`, `ai-gent.azure-devops.org`, `ai-gent.platform`).
  - `repo:issues` finds, reads, creates and updates issues and work items:
    Azure Boards WIQL, states and links; Jira JQL and transitions; GitHub,
    GitLab and Bitbucket issues. It follows the project's templates and
    required fields, and changes only what you asked for.
  - `repo:pr` reads pull and merge requests with their checks, diffs and
    review threads, opens one with the project's template and linked
    items into the branch `git:workflow` says, and comments, approves and
    merges only when asked, never past red checks or branch protection.
- **A `repo` guard hook** (and its OpenCode port): every
  `reporun … --write` is a question for you.
- **`repo:sync`: the specs on the tracker, kept in step.** It mirrors each
  Spec Kit feature as an item (a GitHub issue, Azure Boards Feature or
  Epic, GitLab issue, Jira Epic) and each user story as a child item
  (sub-issue, User Story/PBI with a parent link, linked issue, Story),
  with the story's tasks as a checklist, and records them in
  `specs/NNN-*/tracker.md`. `specsync` derives every state from the
  repository: a story is to-do, in progress when a task is checked, in
  review when all are, and done when the feature is Verified; Azure
  states map by category and Jira by transition. Items close at Verified
  only once the work is on the integration branch, which
  `reporun chain` finds from the branches that exist (work branches →
  `dev`/`develop` → [`staging`/`homolog`] → `main`/`master`, asking when
  it's ambiguous); the promotion PR lists `Closes` lines as a backstop.
  Every sync is a `reporun batch`: one confirmation for the whole set,
  steps that reference earlier results, stopping at the first failure
  with what was created still recorded.
- **Pipeline rule 10, tracked features stay in step.** For a feature with
  a `tracker.md`, `project:spec`, the build stages and `qa:e2e` sync at
  their hand-off, story branches carry the ref, commits say `Refs <ref>`,
  and `project:status` reports features out of step with the tracker.
  `git:workflow` treats a tracked feature's refs as confirmed.
- **A `secrets` guard hook**, with the same rules in the OpenCode guard
  plugin (parity-tested) and new OpenCode `permissions` rules. It denies
  anything that would show a secret value — `pass show`, a bare
  `pass <entry>`, `-c`, `-q`, `edit`, `grep`, `generate`, `otp`, `gpg` on
  the store — as well as `pass insert` by the agent, and `pass-run` with an
  `ai-gent/db/` entry or with a command that can print its environment. It
  asks before `pass rm`, `mv`, `cp`, `init` and `git`.

### Changed

- **Database passwords come from pass first.** `dbrun` reads a profile's
  password from `_PASSWORD=pass:<entry>`, else from `ai-gent/db/<profile>`
  when that entry exists, and only then from a plain value in the profiles
  file. It decrypts only to connect, never to list or classify, and stops
  with the unlock command when the store is locked. `dbrun profiles` shows
  where each password comes from (never the value) and flags plain-text
  ones; the new `dbrun secrets migrate <PROFILE>` moves one into pass
  without showing it and removes its line. `db:connect` now adds profiles
  without a password line and has you run `pass insert`.
- `devsecops:watch` reads runs through `reporun` when the platform's CLI
  isn't installed or signed in, and `git:workflow`'s issue linking
  searches through `repo:issues` instead of `curl` with a token from the
  environment.

## 2.2.0 — 2026-10-15

### Added

- **`devsecops:watch`, a new skill.** It follows CI/CD runs to the end and
  explains failures. It finds the runs a commit started (and the ones they
  chain to), watches them in the background, reads only the failed steps'
  logs, and classifies the cause with evidence: code or test, flaky,
  runner, permissions, a secret missing by name, a dependency that moved,
  a missing tool, an outage. It checks secrets (names only), variables,
  environments and token permissions when they explain a failure, and
  re-runs or cancels only when asked, never a deploy or publish without a
  go-ahead. Each platform reference in `devsecops` gains an "Observe a run"
  section: GitHub Actions (`gh`), GitLab CI (`glab`), Azure Pipelines
  (`az pipelines`, `az devops invoke`), Bitbucket, Jenkins and
  Forgejo/Gitea (REST). `devsecops:pipeline` now follows the first runs of
  what it writes with it.
- **Pushed means watched, across the product pipeline.** A new rule in
  `shared/pipeline.md`: after every push, merge or promotion, the stage
  that made it follows CI with `devsecops:watch`, and done means green in
  CI. A red run caused by the change is fixed on the same branch and
  committed; pushing the fix is asked, unless the user gave explicit
  permission beforehand to run the project on its own. It stops after 3
  rounds still red. Verified now requires the suites to pass in CI, and
  red CI moves a status back. `frontend:build`, `backend:build`,
  `frontend:tui`, `qa:e2e`, `agents:orchestrate` and `project:status`
  (which now reports CI on the default branches) follow it.
- **`git:workflow`'s autonomous-run exception.** Explicit up-front
  permission to carry out a project on its own covers pushing work
  branches, `dev` and CI fixes; never force-pushes, remote deletions or
  promotions it doesn't name. The guard hooks still ask on every push.

### Fixed

- The docs site's landing text and link preview no longer hardcode the
  plugin and skill counts, which had gone stale; the live counts stay.

## 2.1.0 — 2026-10-15

### Fixed

- **Docs site footer.** The license reads "GPL v3+" with a copyleft mark,
  linked to `LICENSE` at the build's tag; "Source on GitHub" and the
  plugin and skill counts are gone, since the version links already lead
  to the repository.

### Changed

- **The docs site's theme switch moved to the footer**, as sun and moon
  icon buttons with the current theme pressed, in place of the header's
  "Toggle theme" text. `project:docs` now describes this footer (versions,
  license, theme switch) for every site it builds.

## 2.0.1 — 2026-10-15

### Fixed

- **`project:docs` applies the version footer to existing sites too.** A
  run on a site that already exists audits it against the footer,
  source-link and deploy-after-release rules, Phase 5 adds the version
  tests, and Phase 6 checks the built footer and that no source link
  points at `main`.

## 2.0.0 — 2026-10-15

### Changed

- **BREAKING: `setup.sh` installs for Claude Code alone by default.**
  On a terminal it asks which agents to install for: an fzf selector, or a
  numbered prompt without fzf. Claude Code and the previous choice are
  preselected. Without a terminal, or with the new `--skip-prompt`, it
  installs the previous choice, or Claude Code alone the first time. opencode
  is no longer installed just because it is present, but an existing install
  that generated opencode entries keeps opencode chosen. `--target` now takes
  a comma-separated list, and `all` means every agent found on the machine.
  The choice is kept in `~/.local/state/ai-gent/targets`.
- **The docs site shows skills as Claude Code commands** (`/qa:load`). The
  `plugin-skill` name stays for opencode, Codex, Cursor and the others, and
  in the page URLs.

### Added

- **Codex, Cursor, Gemini CLI, GitHub Copilot, Amp, Kiro and Windsurf**, all
  opt-in. Each skill gets a generated `<plugin>-<skill>` entry file. The first
  five share `~/.agents/skills`, so the entries are installed once and no
  skill is listed twice. Kiro uses `~/.kiro/skills` and Windsurf
  `~/.codeium/windsurf/skills`. These agents don't enforce the git and db
  guards; for them the guards are instructions only.

### Fixed

- **`project:docs` version footer.** The footer now lists each versioned
  part of the project and then the site itself, as
  `<project>@v<version> · docs@v<docs version>`. Each entry links to the
  repository tree at its release tag, or at the commit for a build past
  the tag. The deploy runs after the release workflow, so it shows the new
  version instead of the previous one. The details are in the new
  `references/version-footer.md`. ai-gent's own site follows the rule
  (`ai-gent@v… · docs@v0.1.0`).
- **Docs site source links** point at the tag the site was built from (or
  the commit), not `main`, and `project:docs` now asks for the same.
- **`scripts/release.py`** now bumps the manifests listed in `release.json`
  (here `docs/site/package.json`) alongside the plugins. Before, a
  `release.json` replaced the plugins instead.

## 1.12.0 — 2026-10-11

### Added

- **`agents:orchestrate`, a new `agents` plugin.** Runs a spec'd feature
  or task list with role-separated agents — `thinker` plans and decides,
  `builder` implements, `reviewer` checks in a fresh context, `scout`
  searches — routed by task to spend tokens where they matter:
  self-contained cards, short reports, diffs instead of trees, effort per
  card, a cap on parallel agents, resume after limits, a status ledger, a
  worktree per parallel branch, and merges, pushes and releases always
  asked. Agent-agnostic (Claude, Codex, OpenCode and others), with Claude as
  the default. Roles and their model mapping live in the new
  `shared/agent-roles.md`, symlinked into `agents` and `project`;
  `project:spec` now tags each task with `Executor`, `Reviewer` and
  `Effort`.
- **`project:pitch`.** The project's presentation page from what the
  repository records — short, medium or large; non-tech, basic-tech or a
  tech team — as a Claude Artifact, a ChatGPT Canvas or a static page in
  `docs/pitch/`. Every number has a source, targets are labelled as
  targets, validation is shown with a "how to read these numbers" note, an
  optional collapsed AI-effort and cost section estimates tokens from local
  agent logs, and changes stack (`--stack`) until applied (`--apply`),
  merging edits made on the live page.
## 1.11.0 — 2026-10-08

### Added

- **A default release methodology.** New `shared/releasing.md` —
  symlinked into the `git` and `devsecops` plugins — captures the flow
  ai-gent and dottod both run: Conventional Commits decide the bump
  (`feat` minor, `fix`/`perf`/`refactor` patch, `!`/`BREAKING CHANGE`
  major), a plan script plans then applies, a push-to-main workflow
  checks, tags a plain-SemVer annotated tag and publishes, with
  hand-written `## Unreleased` notes winning over generated ones. It
  splits the rest by product shape (per-plugin manifest bumps vs. a
  single-product tag), makes checksums conditional on shipping files
  (signing points to `devsecops:supply-chain`), keeps the release gate
  unskippable, and closes the `release/*`-branch ambiguity.
  `devsecops:pipeline` now defaults to it for the Release stage;
  `git:workflow` defers to it where release automation owns the tags.

## 1.10.0 — 2026-10-08

### Added

- **Update notice at session start.** A Claude Code `SessionStart` hook
  (in the git plugin) prints one line when a newer ai-gent release is
  known. The check behind it (`scripts/update-check.sh`) reads a weekly
  cache and refreshes it detached, so startup never touches the network;
  pinned checkouts stay silent and `AI_GENT_NO_UPDATE_CHECK=1` disables
  it. `scripts/ai-gent-update.sh` applies the update by path
  (fast-forward, refuses dirty or pinned trees), and the noticing session
  only proposes — an update rewrites the agent's own instructions, so it
  takes effect next session. opencode has no session-start hook point,
  so the notice is Claude-only for now.
- **`install.sh` reports what it did**: `already at 1.9.0` vs
  `updated 1.8.1 → 1.9.0`, instead of updating in silence.

## 1.9.0 — 2026-10-05

### Added

- **db:** add conn fallback

## 1.8.1 — 2026-10-04

### Fixed

- **docs:** deploy the og-image.png to R2

## 1.8.0 — 2026-10-04

### Added

- **docs-site:** add a generated Open Graph image and preview metadata
- **docs-site:** content, i18n, pages and LLM output
- **docs-site:** scaffold the site
- add skill-docs to sync docs with skill changes
- **project:** have the docs skill register a deploy environment

### Changed

- **docs-site:** load the Markdown renderer lazily
- **docs-site:** ship English only, keep the i18n architecture
- **scripts:** drive release manifests from release.json

## 1.7.0 — 2026-10-02

### Added

- **`skill-docs`: keep ai-gent's own docs in sync with skill changes.**
  A repo-local skill (`/skill-docs`) that fires after adding, updating,
  renaming or removing a skill or plugin: it walks the docs-site
  reference, README, CHANGELOG and AGENTS.md, then `setup.sh` and
  `scripts/check.sh`, so a skill change never lands with stale docs.

- **`project:spec` writes a good constitution when the project has none.**
  A new `plugins/project/skills/spec/references/constitution.md` carries
  the default text, the gate test, and the bar a finished constitution
  clears.

  The central idea: Spec Kit's plan template derives its Constitution
  Check *from the constitution file*, so the test of a principle is
  whether it can be expressed as a pass/fail check with named evidence.
  A principle you can't gate is a value, not a principle. Each of the
  eight defaults therefore carries a `Checked by:` line naming its gate —
  OWASP ASVS L2 where personal data is handled, WCAG 2.2 AA, tests
  required per story (overriding the Spec Kit template's "tests
  OPTIONAL"), contract-first API, privacy minimisation, stated
  performance budgets, observability, and `git:workflow` versioning.

### Changed

- **The Spec Kit contract moved to `shared/spec-kit.md`.** The five-step
  flow, its gates, its owners and the CLI-vs-pipeline divergences now live
  beside `shared/pipeline.md`, symlinked only into the four plugins that
  act on `specs/` (project, frontend, backend, qa) instead of six. An
  edit to the Spec Kit flow bumps four plugins rather than six, and the
  ten skills that read the pipeline for ownership alone stop loading a
  section they never used. `shared/pipeline.md` keeps the chain, the
  artifact owners and the rules every stage follows.
- Removed `db`'s unused `references/pipeline.md` link — no db skill ever
  read it, so a pipeline edit was bumping that plugin for a contract it
  never consults.

### Fixed

- **`project:spec` no longer implies it may overwrite an existing
  constitution.** It loads one and amends it under the document's own
  Governance rules, keeping the author's wording; a thin constitution
  missing its gates is amended, not rewritten.

## 1.6.0 — 2026-10-02

### Changed

- **Spec Kit flow is now explicit**: every feature goes through
  `specify → clarify → plan → tasks → implement`, each step with a gate
  that must hold before the next one starts. `clarify` is a step in its
  own right (a feature with an open `[NEEDS CLARIFICATION]` is not
  planned), and `implement` is named rather than implied.
- **`implement` is the build stages' step.** `frontend:build` and
  `backend:build` adopt `/speckit-implement`'s contract — context load,
  the installed template's phases, tests before code, `- [x]` as each task
  lands, halt on failure, validation at the end — scoped to their own
  `## Frontend` / `## Backend` section of `tasks.md`. The bare command is
  never run over a multi-layer `tasks.md`, since it has no scoping flag
  and would tick another stage's tasks.
- **`/speckit-converge` joins the loop.** Each build skill runs it after a
  feature's last checkpoint; anything still unbuilt is appended as
  `## Phase N: Convergence (<Layer>)` and implemented before the feature is
  marked Implemented. A feature is Implemented only once it has converged.
- `project:status` reports a feature blocked by an open clarification
  marker, and a feature claimed Implemented with unchecked Convergence
  tasks, as contradictions.
- `shared/pipeline.md` documents where the CLI and the pipeline disagree
  (phase names, "tests are optional", whole-file ticking, converge's
  heading) and which one wins.
- **README:** the pipeline flowchart now names the four steps inside
  `project:spec` and marks the build stages as *implement + converge*,
  and the status diagram's transition to Implemented reads "build
  checkpoints pass + converge", matching the pipeline's statuses.

## 1.5.1 — 2026-09-30

### Fixed

- **devcontainer:** point the cleanup rules at the shared containers reference

## 1.5.0 — 2026-09-29

### Added

- `project:survey` — first contact with a repository: stack and versions,
  layout and build/test/run commands, CI and containers, history and
  conventions, how far the main branches (`main`, `master`, `develop`,
  `dev`, `homolog`, `staging`) drift from each other and their remotes,
  work in flight, red flags; ends in the stage to run next.
- `project:recap` — back to a project after a pause or a stalled
  session: where the last session left off, read from **either** Claude
  Code or OpenCode whichever you run in (requests, unfinished work,
  unanswered questions, a stop mid-task); what changed since, by you, the
  remote and others; the conflicts between the two; one next step.
- `plugins/project/scripts/sessions.py` (session digests for both tools,
  secrets redacted, tool output left out) and `repo_state.py` (a
  read-only git snapshot), tested by `test_scripts.py` in `scripts/check.sh`.

- `scripts/test-dbrun-engines.py` — `dbrun` end to end against real
  PostgreSQL, MySQL, MariaDB, SQL Server and Oracle containers, one engine
  at a time with memory caps (`--engine` for one); run before pushing a
  `dbrun` change, not part of CI.

- `compact` plugin — `compact:code` reads source code token-lean: a
  lexer-aware, self-verified compact view (strings, comments and
  preprocessor lines kept) and an outline with original line numbers, for
  Java, C#, C/C++, Go, Rust, JS/TS, Kotlin, PHP and more. Read-only: the
  writing and formatting side of the original skill is left out. Pygments
  comes through `uv`; tested by `test_compact.py` in `scripts/check.sh`.
  Its verifier is stricter than the original's: spacing inside any string,
  operators fused across a removed space, and (with tree-sitter) a result
  that no longer parses are all rejected; SCSS and Less files with `//`
  comments keep their lines, since Pygments misses some of those comments
  and code could otherwise be joined into one.

### Changed

- `scripts/check.sh` pins the Pygments that `compact:code`'s tests run with
  (`PYGMENTS_VERSION`) and the uv fetched through pipx (`UV_VERSION`), as
  it already pinned shellcheck, so local runs and CI agree.
- The `git` guard (and its OpenCode port) follows the branch chain: it
  also asks before commits or merges on `homolog`/`staging` and before
  commits made directly on `dev`/`develop`; merges into `dev` pass, and a
  conflicted one is concluded with `git merge --continue`.
- `git:workflow` asks for a commit by showing each commit's message with the
  files it stages, one block per commit. Inside an approved development
  workflow (a pipeline stage's phases, Spec Kit tasks, a plan the user said
  to execute) it commits as each task or phase finishes without asking, and
  lists the commits in the handoff; merges, pushes and promotions still ask.
- `git:workflow` follows a branch chain — `main`/`master` >
  `homolog`/`staging` > `dev`/`develop` > work branches: every branch
  starts from and merges into `dev` (conflicts settled there), and `dev`
  is promoted one level at a time up to `main`. `dev` is created from
  `main` when it doesn't exist, from the remote when only the remote has
  it, recreated at the remote's point when it's purely behind it, and
  used as it is when it's only behind `main`; a `dev` diverged from its
  remote stops for a question, with a backup branch suggested.
  When `dev` has fallen far behind the levels above, the skill flags it and
  asks; if the user agrees, work branches off the highest current level and
  merges back into it, leaving `dev` alone. Promotion into `main` needs its
  own explicit request.

- `shared/reading-code.md` — how skills that read code in bulk keep its
  token cost down: map first, `compact:code` for large or many
  brace-language files, `sed -n`/`cat` instead of line-numbered Reads for
  the rest, exact lines Read before an edit. Linked into `project`, `db`,
  `qa`, `backend` and `frontend`; `survey`, `introspec`, `retrofit`,
  `refactor`, `db:review`, `qa:review`, `backend:build` and
  `frontend:build` point to it.

- `setup.sh` prints a summary instead of a line per skill: on a terminal
  the current item is shown on one line rewritten in place, and each
  section ends with one line per status and its count (`[ok] [8/9]`,
  `[link] [1/9] compact`, skip reasons below), in color, bold and italics
  where the terminal has them (`NO_COLOR` turns them off). Without a
  terminal only the summary is printed; `--verbose` restores one line per
  item.

- The pipeline contract (`shared/pipeline.md`) places `project:survey`
  before `project:introspec` and `project:recap` alongside
  `project:status`, both report-only, and its versioning rule follows the
  branch chain.

### Fixed

- `project:spec` bootstraps Spec Kit with `--ignore-agent-tools`: `specify
  init --integration claude` stopped when no `claude` CLI was on PATH
  (OpenCode, a sandbox), although the agent running it is the integration.
- `dbrun`, tested end to end against MariaDB 11.4, SQL Server 2022 and
  Oracle Free 23 (and again on PostgreSQL 17 and MySQL 8.4):
  - SQL Server `apply` always rolled back: the session set `SET NOCOUNT
    ON`, which hides row counts from the driver.
  - `--explain` returned the echoed statement on SQL Server and failed on
    Oracle (`ORA-02000`); both now return the plan.
  - `restore` left behind objects the plan created. PostgreSQL, MySQL and
    MariaDB backups now recreate the whole database.
  - Plans in system databases (SQL Server `master`, which can't be
    restored; MySQL `mysql`; …) are refused.
  - On remote targets, SQL Server locking table hints and `NEXT VALUE
    FOR` / `seq.NEXTVAL` are refused as writes.
  - Without a backup (Oracle), `apply` no longer offers a `restore` that
    can't work.

## 1.4.0 — 2026-09-26

### Added

- Containerized browsers: `plugins/qa/references/browsers.md` makes the
  `selenium/standalone-*` family (Chrome, Firefox, Edge, Chromium) the
  execution environment for e2e journeys and screenshots — Selenium
  WebDriver by default on greenfield, Playwright kept where the project
  already uses it, host driver installs banned. WebKit has no standalone
  flavor and stays a documented Playwright-container exception.

### Changed

- `qa:e2e`, `qa:strategy`, `frontend:build` screenshots, `project:docs`
  e2e and the `devcontainer:infra` catalog point at the containerized
  browsers; CI runs the same images as local.

## 1.3.0 — 2026-09-26

### Added

- OpenCode V2 support: `setup.sh` writes the native `permissions` array
  (`shell` instead of the legacy `bash`) and registers `opencode/guard/`, an
  OpenCode V2 plugin that enforces the git and db guards mechanically — it can
  raise `ask` or `deny` and checks the current branch, which a shell pattern
  cannot. Its rules are a port of the shell guards, kept identical by a parity
  test (`opencode/guard/test/rules.test.mjs`, run by `scripts/check.sh`).
- `skill` denies for each plugin skill's short name, so OpenCode V2 shows only
  the namespaced `<plugin>-<skill>` skills, not the colliding IDs it also finds
  in `~/.claude/skills` — which V2 has no switch to disable.

### Changed

- `setup.sh` drops the `OPENCODE_DISABLE_CLAUDE_CODE_SKILLS` shell-profile edit
  (the variable no longer exists in OpenCode V2) and the `jq` config path; the
  OpenCode configuration is edited by `scripts/opencode-config.py`.
- The README verifies OpenCode with `opencode debug config` and
  `opencode plugin list` (`opencode debug skill` was removed in V2).

## 1.2.0 — 2026-09-25

Container-first development, three skills for existing codebases, LLM-
readable docs, automated releases — and fixes from a dogfood run of
`project:init` → `project:architecture` → `project:spec` on a sample
product.

### Added

- `setup.sh` offers, asking `[Y/n]`, to merge permission rules that mirror
  the git and db guards into `~/.config/opencode/opencode.json` (with `jq`,
  else `python3`; only missing keys, appended after the user's, with a
  backup; a file with comments is left alone), and to add
  `OPENCODE_DISABLE_CLAUDE_CODE_SKILLS=1` to the shell's rc file.
  `--yes` applies both, `--no-config-edits` skips both, `--uninstall`
  removes only what was added.
- `frontend:tui` — terminal interfaces, built only when the user asks for
  one: a TUI and the CLI it sits on (subcommands, `--json`, exit codes),
  or a CLI alone. Stack guide for Go/Bubble Tea (default), Rust/Ratatui,
  Python/Textual, Java/Lanterna, TypeScript/Ink and .NET/Spectre.Console or
  Terminal.Gui; snapshot, keystroke and `vhs` checks; terminal hygiene;
  packaging. `frontend:uiux`, `frontend:spec` (`tui.md`),
  `project:architecture`, `qa:e2e` and `project:docs` cover the terminal
  surface when one was requested.
- `db` plugin — `db:connect`, `db:inspect`, `db:review`, `db:investigate`
  for PostgreSQL, MySQL/MariaDB, SQL Server, Oracle and SQLite, all through
  the `dbrun` runner: remote databases are `SELECT`-only in every
  environment and changes to them are scripts for a person to run; only a
  proven local container of the project can be written to, after a plan,
  the user's confirmation and a backup; results are masked by default;
  every statement is logged before it runs. A guard hook denies direct
  client calls with writing SQL and asks before any other.
- `project:introspec` — reverse-engineers an existing codebase into the
  pipeline's artifacts (brief, as-is architecture, domain model, Spec Kit
  features with evidence-based statuses, rebuilt OpenAPI contract, SBOM),
  labelling every claim Observed, Inferred or Assumed; may read a dev
  database, never production.
- `project:retrofit` — in-place upgrades with behavior frozen behind
  characterization tests, at level `patch`, `minor` or `major`, with
  reachability-based CVE triage and an end-of-life table.
- `project:refactor` — redesign that keeps the core invariants, records
  each business change for approval (`docs/product/bcr/`), and migrates
  in strangler-style slices.
- `shared/containers.md` — container-first rules shared by `devcontainer`,
  `devsecops` and `project`: Podman first with Docker as fallback, a thin
  `tools` stage as the reference environment for agents and CI, Docker
  Hardened Images pinned by digest, multi-stage builds with bind and cache
  mounts, `.dockerignore`, determinism, resource limits, registry logins.
- `project:docs` emits `llms.txt`, `llms-full.txt` and a Markdown page per
  page and locale, with maturity labels in the text.
- Automated releases: `release.yml` runs the checks on every push to
  `main` and releases when the commits warrant it (`scripts/release.py`,
  tested by `scripts/test-release.sh`).

### Changed

- `devcontainer:setup` builds two layers per module — the tools layer
  (Containerfile, `compose.tools.yml`, task recipes, limits) and the human
  devcontainer, fed by one version source and a `doctor` drift check.
- `devcontainer:workflow` runs tasks through the tools recipes first, and
  every command uses the detected engine instead of `docker`.
- `devcontainer:infra` sets limits, profiles and digest-pinned images on
  every service.
- `devsecops:pipeline` runs CI through the same recipes and documents
  registry logins; `devsecops:supply-chain` hardens images per the shared
  rules.
- `check.yml` is reusable and runs on pull requests; pushes to `main` run
  it through `release.yml`.

### Fixed

- `db` guard hook denies every tool (Bash, Read, Grep, Glob, Edit, Write)
  that touches the credentials file, and checks each command on a line on
  its own — a `dbrun` call no longer exempts the rest of the line.
  `dbrun` redacts the profile's host, user and password from messages and
  log entries.
- `project:spec` bootstraps Spec Kit with `--force`; without it `specify
  init` always stopped with "Current directory is not empty".
- The domain model no longer has a circular dependency:
  `project:architecture` and `project:spec` use it only if it exists and
  derive modules from the brief otherwise.
- `project:spec` keeps Spec Kit's per-story task phases (with tests) and
  points each story at its `## Frontend` / `## Backend` sections, runs
  `/speckit-analyze` per feature, follows `/speckit-clarify`'s
  one-question flow, and fills `Feature Branch` with the `git:workflow`
  branch.
- The pipeline contract covers `.specify/feature.json` and
  `SPECIFY_FEATURE` (so parallel stages don't act on the wrong feature),
  `checklists/`, and `speckit-taskstoissues` (remote issues only on
  request).
- Status words: feature statuses stay in `specs/README.md`; documents are
  `Draft` / `Accepted`; ADRs use MADR's statuses.
- QA personas come from the product's roles and authorization rules, and
  log in however the architecture's identity decision says (dev IdP,
  Mailpit-captured magic link, or seeded credentials).
- `x-status` lives in the contract's `info` object.
- Installer tests tag unique commits, so they pass in a repo that has
  release tags.

### Changed

- `project:architecture` decides the stack (new dimension 12) and writes
  ADRs only for contested decisions; obvious defaults get a one-line
  reason in the decisions table.
- Stages point to the pipeline's clarify rule instead of restating it.

### Added

- `project:spec` behavior eval: bootstrap in a non-empty repository.

## 1.1.0 — 2026-09-24

### Added

- `git` plugin: `git:workflow` (formerly the `git-workflow` skill) with a
  `PreToolUse` guard hook that blocks `--no-verify`, co-author trailers
  and force pushes without a lease, and asks before pushes, commits or
  merges on `main`/`master`, `branch -D`, `reset --hard`, `clean -f`,
  `commit --amend`, history rewrites and `gh pr create`.
- `devsecops:iac` — infrastructure as code (OpenTofu/Terraform by
  default) for the environments the architecture chose.
- `project:status` — read-only pipeline status and next-stage
  recommendation.
- `git:workflow`: tag and release rules (plain SemVer, no `v` prefix
  unless the repo already uses one).
- `scripts/check.sh` (metadata, references, symlinks, shellcheck, guard
  and installer tests) and a GitHub Actions workflow that runs it.
- Trigger evals for every plugin skill (`plugins/*/evals/`, run with
  `claude plugin eval`).
- `AGENTS.md` (also `CLAUDE.md`) with the conventions for editing skills.
- `install.sh`: `AI_GENT_BRANCH` accepts a tag, to pin a release.

### Changed

- Skill descriptions shortened to at most 400 characters, which halves
  what every session loads (about 4.0k → 2.1k tokens for all plugins).
- `devcontainer:infra` moves identity (OAuth2/OIDC/SAML/LDAP) and mail
  into `references/`, `devcontainer:workflow` moves Docker-in-devcontainer
  and its worked example, and `git:workflow` moves issue linking; each
  is read only when a run needs it.
- **Breaking:** `/git-workflow` is now `/git:workflow` in Claude Code
  (still `git-workflow` in opencode). Re-run `setup.sh`.
- `project:docs` defers to `git:workflow` instead of restating its rules,
  and pins TypeScript to the current stable major rather than 7.

## 1.0.0 — 2026-09-24

First release: the `devcontainer`, `project`, `frontend`, `backend`,
`qa` and `devsecops` plugins, the shared product-pipeline contract, the
`git-workflow` skill, and `setup.sh` / `install.sh` for Claude Code and
opencode.
