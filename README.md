# ai-gent

Skills and plugins for [Claude Code](https://code.claude.com/docs/en/overview) — and, opt-in, [opencode](https://opencode.ai/v2/docs), Codex, Cursor, Antigravity, GitHub Copilot, Amp, Kiro and Windsurf — kept in one repository and linked into place, so there's one place to edit.

They cover the whole path of a software project, from idea to docs site, plus the tooling around it:

- **A product pipeline:** brief → architecture → specs → frontend, backend and QA → docs. There are also stages for existing codebases.
- **Container-first development environments.**
- **CI/CD and supply-chain security.**
- **Red, blue and purple team security testing** — application, infrastructure and AI/LLM, scoped and authorized first.
- **Safe database access**, with passwords kept in [pass](https://www.passwordstore.org/).
- **Issues, work items and pull requests** on GitHub, Azure DevOps, GitLab, Bitbucket, Forgejo/Gitea and Jira — and the specs mirrored there, kept in step as the work moves.
- **Token-lean code reading**, verified against the original.
- **git rules**, enforced by a hook.

**Why.** It's free and open source (GPL v3+), with no product behind it: the aim is to take the busywork off developers' days and leave them the interesting parts. It's also frugal with tokens by design — one-line skill descriptions (every session loads them), details read only when a task needs them, CI watched by a small model in its own context, and code read in a compact form when it's long.

## Install / update

```bash
curl -fsSL https://github.com/lucasvmigotto/ai-gent/releases/latest/download/install.sh | sh
```

That downloads the latest release package (`ai-gent-<version>.tar.gz`) and its `SHA256SUMS`, verifies the checksum **before** unpacking anything, unpacks into `~/.local/share/ai-gent/<version>/`, points `current` at it (keeping `previous` for rollback) and runs the package's `setup.sh`, which asks which agents to install for: an [fzf](https://github.com/junegunn/fzf) selector (a numbered prompt without fzf), with Claude Code and your previous choice preselected. Without a terminal, or with `--skip-prompt`, it installs your previous choice, or Claude Code alone the first time. Run the same command again to update. Needs `curl`, `tar`, `bash` and `sha256sum` (or `shasum`); no `git`, no sudo, nothing outside `AI_GENT_HOME` except the agents' skill links.

Pass `setup.sh` flags after `-s --`; the installer's own flags manage versions:

```bash
curl -fsSL https://github.com/lucasvmigotto/ai-gent/releases/latest/download/install.sh | sh -s -- --target claude,opencode,codex
curl -fsSL https://github.com/lucasvmigotto/ai-gent/releases/latest/download/install.sh | VERSION=2.26.0 sh        # pin a release (no update notices until VERSION=latest)
sh ~/.local/share/ai-gent/current/install.sh --list        # installed versions
sh ~/.local/share/ai-gent/current/install.sh --rollback    # current <-> previous
sh ~/.local/share/ai-gent/current/install.sh --prune       # keep current and previous only
sh ~/.local/share/ai-gent/current/install.sh --verify-attestation   # also `gh attestation verify` (needs gh; optional)
```

| Variable | Default |
| --: | :-- |
| `VERSION` | `latest` (or `x.y.z`) |
| `AI_GENT_HOME` | `${XDG_DATA_HOME:-~/.local/share}/ai-gent` |
| `AI_GENT_RELEASE_BASE` | the repository's GitHub releases; any `<base>/<version>/` directory with the tarball and `SHA256SUMS` (and `<base>/LATEST` for `latest`) works, `file://` included |

Each release's tarball and `install.sh` carry a [build-provenance attestation](https://docs.github.com/en/actions/security-for-github-actions/using-artifact-attestations/using-artifact-attestations-to-establish-provenance-for-builds); the checksum protects against corruption, the attestation against a tampered asset. Releases are listed in `CHANGELOG.md`.

**Moving from the git clone.** An old install at `~/.local/share/ai-gent` is a git clone; the installer refuses to unpack beside it. Move it aside, install, then repoint the links (`--migrate` is the only thing that ever changes existing links, and it says what first):

```bash
mv ~/.local/share/ai-gent ~/.local/share/ai-gent.clone
curl -fsSL https://github.com/lucasvmigotto/ai-gent/releases/latest/download/install.sh | sh -s -- --migrate
```

**Git mode was removed in 3.0.0.** `AI_GENT_MODE`, `AI_GENT_BRANCH`, `AI_GENT_REPO` and `AI_GENT_DIR` are no longer read: the installer stops when one is set and prints the steps above. Remove them from your shell profile.

When a Claude Code session starts with the git plugin installed, a SessionStart hook runs `ai-gent update --check` (the package's `bin/ai-gent`; `scripts/update-check.sh` when the binary is missing) and prints at most one line a day if a newer release is known — the check reads a cache refreshed in the background and never blocks startup:

```text
[ai-gent] update available: 2.27.0 -> 2.28.0 - run: ai-gent update (propose first, never self-apply in-session)
```

A pinned install (`VERSION=x.y.z`, which writes a `pinned` marker) stays silent, `AI_GENT_UPDATE_DAYS` widens the check interval (default 7), and `AI_GENT_NO_UPDATE_CHECK=1` disables the check. An update rewrites the agent's own instructions, so the session that notices it only proposes — applying it (`ai-gent update`, or `scripts/ai-gent-update.sh`, which re-runs the installer) takes effect next session. `ai-gent update --check --json` reports the same state for scripts, `ai-gent update --rollback` returns to the previous version, and `ai-gent doctor` checks the install. (opencode has no session-start hook point yet, so the notice is Claude-only for now.)

**Which tools need `uv` and Python.** The installer, `ai-gent` itself (guards in shadow mode, `update`, `doctor`) and the hooks need neither. Python 3 with only its standard library runs the tools not yet ported to `ai-gent` subcommands: `wt.py`, `token_report.py`, `reporun.py`, `specsync.py` and the `project` scripts. `uv` is needed by `compact:code` (it fetches Pygments and the tree-sitter language pack) and by the `db` plugin (`dbrun` fetches the database driver on demand). Each port to an `ai-gent` subcommand removes one of these needs; this sentence is updated with it.

Prefer the GitHub Releases URL above over a mirror: each release's notes list the SHA256 of `install.sh` and of every package under `## Checksums`, and the installer verifies the package against `SHA256SUMS` before unpacking.

With the devcontainer plugin installed, a second SessionStart hook reports the project's container leftovers — dangling images and volumes carrying its `me.lucasvmigotto.ai-gent.project` label, volumes of worktrees that are gone, buildah working containers from interrupted builds — and a container store under its disk floor (20 GB or 10 % of the disk, whichever is larger). It only reports, never removes; it's silent when there's nothing to say, and `AI_GENT_NO_LEFTOVERS_CHECK=1` disables it. Removal stays label-scoped and in the skills (`wt.py remove`, `wt.py finish`, the project's `clean` recipe, `containers.md` §9a).

> [!TIP]
> Piping a script into `sh` runs it unseen. To read it first, download, inspect, then run:

> ```bash
> curl -fsSLo install.sh https://github.com/lucasvmigotto/ai-gent/releases/latest/download/install.sh
> less install.sh && sh install.sh
> ```

### `setup.sh`

Re-run it after adding, renaming or removing a skill or plugin, or after changing a plugin skill's description. It's idempotent, and it prunes whatever it installed whose source is gone. Edits to skill bodies need no re-run in a clone, since everything points straight at the tree; in a package install the tree is read-only by intent (a new version replaces it). `--migrate` repoints links that lead into another ai-gent tree (the old clone) to this one.

> [!NOTE]
> Every agent reads its set of skills (and Claude Code its hooks) when a session starts. After running `setup.sh`, start a new session.

| Flag | Effect |
| --: | :-- |
| `--target <agents>` | which agents to install for, comma-separated, instead of the selector: `claude`, `opencode`, `codex`, `cursor`, `antigravity`, `copilot`, `amp`, `kiro`, `windsurf`, or `all` (every agent found on this machine) |
| `--skip-prompt` | no selector: the previous choice, or Claude Code alone the first time |
| `--dry-run` | show what would change |
| `--force` | back up (`<name>.bak-<timestamp>`) and replace a real directory or foreign symlink in the way |
| `--migrate` | repoint links that lead into another ai-gent tree (the old git clone) to this one; without it they are only reported |
| `--uninstall` | remove everything the script installed, or only for `--target`, including the opencode config edits below |
| `--yes` | apply the opencode config edits without asking |
| `--no-config-edits` | never edit `opencode.json` or a shell profile; print what to add instead |
| `--verbose` | one line per skill and plugin instead of the summary |

Each section ends with a line per status and how many items have it (`[ok] [8/9]`, then `[link] [1/9] compact`, and the reason for any skip); on a terminal the item being processed is shown on a single line as it goes, in color unless `NO_COLOR` is set.

The choice is kept in `${XDG_STATE_HOME:-~/.local/state}/ai-gent/targets`; an install from before the selector that had generated opencode entries keeps opencode chosen. `CLAUDE_SKILLS_DIR`, `OPENCODE_SKILLS_DIR`, `OPENCODE_COMMANDS_DIR`, `AGENTS_SKILLS_DIR`, `KIRO_SKILLS_DIR` and `WINDSURF_SKILLS_DIR` override the target directories. `~/.claude/skills/synced/` is managed by [claude.ai](https://support.claude.com/en/collections/14445694-claude-code) skill sync and is never modified.

**Claude Code.** Each `plugins/<name>/` (and any `skills/<name>/`) is symlinked into `~/.claude/skills/`. A plugin directory there loads as `<name>@skills-dir`, with no marketplace, install step or plugin cache involved. Check a plugin, including its token cost, with `claude plugin details <name>@skills-dir`.

**opencode.** opencode has no plugin namespaces, so for each plugin skill, `setup.sh` generates:
- a `~/.config/opencode/skills/<plugin>-<skill>/SKILL.md` stub, with the real description and an instruction to read and follow the source file in this repository;
- a `/<plugin>-<skill>` command in `~/.config/opencode/commands/`.

opencode V2 also scans `~/.claude/skills`, where plugin skills appear under short, colliding names (`spec`, `build`, …), and it doesn't run Claude Code's guard hooks. So `setup.sh` offers one edit, asked `[Y/n]`, to `~/.config/opencode/opencode.json` (created if absent, a backup kept, a file with comments left alone):

| Edit | What it does |
| --: | :-- |
| the native V2 `permissions` rules | the rules from [Guard hooks](#guard-hooks), with `shell` in place of the legacy `bash`, only the ones you don't already have, appended after yours so they win |
| a `plugins` entry for `opencode/guard` | registers the OpenCode V2 guard plugin, which enforces the same git, db, secrets and repo guards mechanically (opencode runs no Claude hooks) |
| one `skill` deny per plugin skill's short name | hides the colliding IDs opencode finds in `~/.claude/skills`, leaving only the namespaced `<plugin>-<skill>` skills |

The rules are built by `scripts/opencode-config.py`. Your own rules always stay; a rule of yours with the same action and resource is reported and kept. Check the result with `opencode debug config`, and list the active plugins with `opencode plugin list`.

> [!NOTE]
> A config with comments (JSONC) is never rewritten, since that would strip them: `setup.sh` prints the rules to add instead. With no terminal to ask on (a pipe, CI), it edits nothing unless you pass `--yes`, and prints what to add. `--uninstall` removes only what it added. Your own rules always stay; when one of yours has the same pattern, yours is kept and reported.

**Codex, Cursor, GitHub Copilot, Amp, Kiro, Windsurf, Antigravity.** These read `SKILL.md` folders but have no plugin namespaces and run no Claude Code hooks. `setup.sh` generates the same `<plugin>-<skill>` entry files as for opencode (real files, not symlinks, which Cursor skips), plus one per personal skill:

| Agent | Directory |
| --: | :-- |
| Codex, Cursor, GitHub Copilot, Amp | `~/.agents/skills/`, shared: all four read it, so choosing several installs it once and no skill is listed twice |
| Kiro | `~/.kiro/skills/` |
| Windsurf | `~/.codeium/windsurf/skills/` |
| Antigravity | `~/.gemini/config/skills/` — its own native Agent Skills location |

> [!WARNING]
> On these agents the [guard hooks](#guard-hooks) are instructions only, not enforced. Some of them (Cursor, for one) also read `~/.claude/skills`, where plugin skills appear under short names (`spec`, `build`, …) next to the `<plugin>-<skill>` entries; prefer the namespaced ones.

### Support tiers

<!-- Generated from shared/tiers.json; scripts/consistency.py fails when the rows differ. -->

| Tier | Agents | Promise |
|---|---|---|
| Tier 1 | `claude` | Fully supported: every feature is developed and tested here. |
| Tier 2 | `codex` | Supported: in the required CI install test. Only what the matrix marks yes is verified. |
| Tier 3 | `opencode`, `cursor`, `antigravity`, `copilot`, `amp`, `kiro`, `windsurf` | Best-effort and frozen: out of the required CI, nothing removed in 3.x. |

The per-feature matrix is on the docs site's compatibility page.

## Usage

Ask for what you want and the matching skill loads: "set up CI for this repo", "model the domain", "why is this record wrong in the database". Or invoke one directly:

| | Claude Code | opencode | other agents |
| --: | :-- | :-- | :-- |
| a plugin skill | `/project:init` | `/project-init` | `project-init`, the agent's own way (`$project-init` in Codex, `/project-init` in Cursor) |
| with arguments | `/qa:load 2000 concurrent users` | `/qa-load 2000 concurrent users` | `qa-load` and the request: "2000 concurrent users" |

> [!TIP]
> Every enabled plugin's skill descriptions cost context in every session, about 6k tokens for all twelve plugins together (`project` alone about 1.3k; `claude plugin details <name>@skills-dir` shows one plugin's cost). Turn off the plugins a project doesn't need, for that project only:
>
> ```bash
> claude plugin disable devsecops@skills-dir --scope project   # writes .claude/settings.json
> claude plugin disable qa@skills-dir --scope local            # .claude/settings.local.json, not committed
> ```

**Models.** Skills run on your session's model, with one exception: `devsecops:watch` runs on the small model (Haiku in Claude Code) in a context of its own, because following CI is triage, and hands any fix back to your session. `agents:orchestrate` routes its work the same way: a strong model plans and reviews, a fast one builds, a small one searches. Both use one table, `shared/agent-roles.md`, which also says how each other agent gets the same: opencode commands as subtasks (`setup.sh` writes them, on `AI_GENT_OPENCODE_MODEL_SMALL` when you set it), and custom agents or subagents in Codex, Cursor, Antigravity, Copilot and Kiro.

`ai-gent delegate verify-sources` reports lexical term matches with a separate
`not-assessed` semantic status. Exit 0 means all terms occur, including in a
negated statement; it does not certify support or task acceptance. Reports are
versioned and retain source digests. Unix local-file containment is tested. The
Windows handle-based adapter is implemented and cross-compiles; native Windows
qualification is still pending.
Other unsupported hosts report their limitation explicitly. Prefer root-relative
local sources; absolute source paths must share the selected root's spelling.
Equivalent paths through aliases are reported unavailable.

## Contents

**Product pipeline**

- `plugins/project/`
  - `init` — idea or references → product brief with the shared glossary, web-researched, cited and challenged
  - `architecture` — drivers and usage volumes → capacity model, topology, hosting, API style, data stores, stack, ADRs
  - `spec` — brief + architecture → Spec Kit constitution, features, plans, tasks and the contract skeleton
  - `status` — where the pipeline stands (artifacts, feature statuses, gaps, contradictions) and the next stage to run
  - `docs` — static documentation site in `docs/site/`, plus `llms.txt` and Markdown pages for LLMs
  - `survey` — first contact with a repository: stack, layout, history, how the main branches drift, red flags, and what to run next
  - `recap` — back to a project: the hand-off checkpoint, where the last Claude Code or OpenCode session left off (from any local account), what changed since (you, the remote, others), the next step
  - `checkpoint` — a git-excluded hand-off file (`.ai-gent/checkpoint.md`) with the user's requests and rules verbatim, holds, each repository's state and next steps, rewritten at each milestone so another account or session resumes there
  - `pitch` — the project's presentation page (short, medium or large; non-tech, basic-tech or tech team) as a Claude Artifact, a ChatGPT Canvas or a static page, every number sourced
  - `introspec` — reverse-engineer an existing codebase into the full pipeline spec, every claim Observed, Inferred or Assumed
  - `retrofit` — upgrade in place with behavior frozen: `patch` (CVEs), `minor` (adapt code), `major` (breaking upgrades)
  - `refactor` — redesign keeping the core invariants; business changes recorded for approval; incremental migration
- `plugins/frontend/`
  - `uiux` — layout and language vision
  - `spec` — design system and per-feature UI specs in Spec Kit format
  - `build` — implement the web frontend phase by phase
  - `tui` — terminal interfaces, only when you ask for one: a TUI and the CLI under it, or a CLI alone. Stacks: Go/Bubble Tea, Rust/Ratatui, Python/Textual, Java/Lanterna, TypeScript/Ink, or .NET/Spectre.Console or Terminal.Gui
- `plugins/backend/`
  - `domain` — domain model: contexts, aggregates, invariants, lifecycles
  - `spec` — canonical OpenAPI contract and per-feature backend specs
  - `build` — implement the backend, tests and contract first
- `plugins/qa/`
  - `strategy` — risk-based test strategy, per-feature traceability and gates
  - `e2e` — cross-stack journeys (Playwright; terminal journeys for a TUI or CLI); sets features Verified
  - `load` — k6 load, stress, spike, soak and breakpoint tests from the capacity model
  - `review` — audit an existing test suite (mutation testing, flakiness, gaps)

**Environment and delivery**

- `plugins/devcontainer/` — container-first development (see [Containers](#containers))
  - `setup` — per-module multi-stage Containerfiles with a thin `tools` layer that agents and CI run, task recipes (with a label-scoped `clean`) and resource limits, plus devcontainers for people (API and client apart by default)
  - `infra` — simulate databases, queues, storage, SMTP/mail, OAuth2/OIDC/LDAP and more
  - `proxy` — simulate the production reverse proxy
  - `workflow` — run tasks through the tools recipes, or operate the devcontainer day to day
- `plugins/devsecops/` — GitHub Actions by default; GitLab CI, Azure Pipelines, Bitbucket Pipelines, Jenkins, Forgejo/Gitea
  - `pipeline` — design and create CI/CD pipelines, gates, environments and promotion; every new project gets automatic releases (`scripts/release.py` reading the commits, a `CHANGELOG.md`, a release job per platform)
  - `supply-chain` — pinning, updates, SCA/SAST/secret scanning, hardened images, SBOM, signing, provenance
  - `iac` — infrastructure as code (OpenTofu/Terraform by default) for the environments the architecture chose
  - `audit` — security and reliability review of existing pipelines
  - `migrate` — move pipelines between platforms, the release job included
  - `watch` — follow CI/CD runs to the end, explain failures from their logs, and check secrets (names only), variables, environments and permissions; runs on a small model in its own context (Haiku in Claude Code) and hands any fix back
- `plugins/security/` — red, blue and purple team security testing; local targets by default, remote or shared ones only with documented authorization
  - `scope` — the authorization record every other skill here requires first: targets, basis, window, allowed techniques, stop condition
  - `red` — attack simulation across application, infrastructure and AI/LLM, with a threat model and severity-ranked findings
  - `blue` — detection and defense for red's findings or a system on its own: coverage mapped to MITRE ATT&CK/ATLAS, hardening, runbooks
  - `purple` — pair each red finding with blue's fix or detection and retest it, closing the loop with a coverage matrix
- `plugins/db/` — safe database access for PostgreSQL, MySQL/MariaDB, SQL Server, Oracle and SQLite (see [Databases](#databases))
  - `connect` — list, test and classify connection profiles, never showing credentials
  - `inspect` — full discovery of a database: schema, constraints, indexes, routines, links, statistics, ERD
  - `review` — how the project uses its database: mappings vs. schema, migrations, indexes, queries, pooling, rights, backups
  - `investigate` — a scenario and a symptom → hypotheses, evidence, root cause (hand edit vs. application bug), repair
- `plugins/repo/` — issues, work items and pull requests on GitHub, Azure DevOps, GitLab, Bitbucket, Forgejo/Gitea and Jira (see [Platforms and secrets](#platforms-and-secrets))
  - `issues` — find, read, create and update issues and work items (Azure Boards WIQL, Jira JQL and transitions), every change asked first
  - `pr` — pull and merge requests: read them with checks, diffs and review threads; open one with the template and linked issues; comment, approve, merge
  - `sync` — mirror Spec Kit features into the tracker (an item per feature, a child item per user story with its tasks as a checklist) and keep their states in step with `tasks.md` and `specs/README.md`, closing at Verified on the integration branch
- `plugins/secrets/` — credentials in [pass](https://www.passwordstore.org/), never shown to the agent (see [Platforms and secrets](#platforms-and-secrets))
  - `pass` — check pass is ready, list entries by name, give the exact `pass insert` for a database password or a platform token under `ai-gent/<area>/<name>`, and move plain-text secrets into pass
- `plugins/agents/`
  - `orchestrate` — run a spec'd feature with role-separated agents: a strong model plans and reviews, a fast model builds, a small one searches; self-contained cards, a worktree per parallel branch, merges asked first, routed for token-efficient use. On Claude Code every card is tagged and projected in tokens, waves are checked against a budget (`.ai-gent/budget.yaml`) and the real cost is recorded per task (`shared/token-tracking.md`). Agent-agnostic, Claude by default; roles in `shared/agent-roles.md`
  - `parallel` — several features, or a feature's frontend, backend and QA tracks, at once: each on its own branch in a git worktree under `.worktrees/` (kept out of git locally), only where dependencies and file ownership allow, with its own compose project, ports and ownership labels, after a disk check of the container store; branches land on `develop` one at a time in dependency order, checks after each, merges asked first, and each landed track's containers and volumes are removed by label
  - `delegate` — hand simple, bounded tasks to the other code agents you already have (Codex first) in worktrees, offered only when one is detected and you opted in per project (`.ai-gent/delegate.yaml`); Claude briefs, the delegate edits and stops, Claude checks the diff by path, commits with no marker, has a different agent review it and lands it, and takes the task back on a stall or limit. Driven by `ai-gent delegate`; free hosted models get a privacy notice first (spec 041). Built today: the skill, the Codex adapter, the brief builder, the diff and source checks, the scheduler (`ai-gent delegate plan`) and the workers pane. Not built yet: the OpenCode adapter (specified only), a reader for `.ai-gent/delegate.yaml` (the skill records it, the CLI takes `--allow-agent`) and a runner for the cross-agent review (the skill describes the step and Claude runs it by hand); the skill's evals have not been run. In this repository delegation is Codex-only and currently paused by its owner
- `plugins/compact/`
  - `code` — read source code token-lean: a verified compact view (no indentation, newlines or optional spaces; strings and comments kept) and an outline with original line numbers. Read-only. In testing, 29–39% fewer tokens than a line-numbered Read
- `plugins/git/`
  - `workflow` — Conventional Commits, branch-per-context naming, the branch chain (work branches → `develop` → `homolog`/`staging` → `main`/`master`, promotion to `main` only when asked), merge and cleanup rules, tags, issue linking (see [Guard hooks](#guard-hooks))

## Product pipeline

Each stage writes a file the next one reads, so stages can run in separate sessions or on their own. `shared/pipeline.md` is the contract for paths, ownership, statuses and shared rules.

```mermaid
flowchart LR
    classDef optional stroke-dasharray: 5 5

    init["<b>project:init</b><br/>brief.md with the glossary"]
    arch["<b>project:architecture</b><br/>architecture.md, ADRs, stack"]
    spec["<b>project:spec</b><br/>specify → clarify → plan → tasks<br/>Spec Kit features, specs/README.md,<br/>contracts/openapi.yaml skeleton"]
    init --> arch --> spec

    subgraph frontend ["Frontend"]
        direction TB
        uiux["<b>frontend:uiux</b><br/>ux-vision.md"]
        fspec["<b>frontend:spec</b><br/>design system, ui.md per feature"]
        fbuild["<b>frontend:build</b><br/>web client — implement + converge"]
        tui["<b>frontend:tui</b> — only if you ask<br/>tui.md → TUI and CLI"]:::optional
        uiux --> fspec --> fbuild
        fspec -.-> tui
    end

    subgraph backend ["Backend"]
        direction TB
        domain["<b>backend:domain</b><br/>domain-model.md"]
        bspec["<b>backend:spec</b><br/>canonical openapi.yaml, backend.md"]
        bbuild["<b>backend:build</b><br/>API, migrations, contract tests<br/>— implement + converge"]
        domain --> bspec --> bbuild
    end

    strategy["<b>qa:strategy</b><br/>test-strategy.md, qa.md per feature"]
    e2e["<b>qa:e2e and qa:load</b><br/>journeys and load tests → Verified"]
    docs["<b>project:docs</b><br/>docs/site, llms.txt"]

    spec --> frontend & backend & strategy
    frontend <-. the contract .-> backend
    frontend & backend & strategy --> e2e --> docs

    subgraph existing ["Existing codebase"]
        direction TB
        survey["<b>project:survey</b><br/>first contact: stack, history, branches"]
        introspec["<b>project:introspec</b><br/>the spec, rebuilt from the code with evidence"]
        retrofit["<b>project:retrofit</b><br/>upgrades with behavior frozen:<br/>patch, minor, major"]
        refactor["<b>project:refactor</b><br/>redesign, business change records,<br/>incremental migration"]
        survey --> introspec
        introspec --> retrofit
        introspec --> refactor
    end
    existing -. refactor, in review mode .-> arch

    subgraph anytime ["Alongside any stage"]
        direction TB
        status["<b>project:status</b><br/>where things stand, what's next"]
        recap["<b>project:recap</b><br/>back after a pause: last session, what changed"]
        checkpoint["<b>project:checkpoint</b><br/>hand-off for another account or session"]
        devcontainer["<b>devcontainer:*</b><br/>containers, simulated infra"]
        devsecops["<b>devsecops:*</b><br/>CI/CD, supply chain, IaC"]
        db["<b>db:*</b><br/>inspect, review, investigate"]
        git["<b>git:workflow</b><br/>branches, commits, merges"]
    end
```

In plain text: init → architecture → spec → frontend, backend and QA in parallel (each build stage is the `implement` step, converged before Implemented) → e2e and load → docs. For an existing codebase: survey → introspec → retrofit or refactor. Long work keeps a checkpoint; returning to any project: recap.

Every feature's status, per side, in `specs/README.md`:

```mermaid
stateDiagram-v2
    direction LR
    state "In progress" as InProgress
    [*] --> Planned: project:spec (specify → clarify → plan → tasks)
    Planned --> InProgress: a build stage starts
    InProgress --> Implemented: build checkpoints pass + converge
    Implemented --> Verified: qa:e2e (and qa:load) pass in CI
    Verified --> Implemented: a check stops holding
```

- Documents (brief, architecture, UX vision, domain model) stay `Draft` until you accept them.
- Frontend and backend meet only at `contracts/openapi.yaml` and the brief's glossary.
- Specs use GitHub Spec Kit (`specify` CLI 1.x), set up by `project:spec`. Every feature goes through **specify → clarify → plan → tasks → implement**: `project:spec` runs the first four, `frontend:build` and `backend:build` are the `implement` step (each against its own `## Frontend` / `## Backend` tasks), closing with `/speckit-converge` before a feature is Implemented.

> [!NOTE]
> `frontend:tui` and every terminal section of the vision and specs appear only when you ask for a terminal interface. No stage adds one on its own.

### The autonomous flow

Questions come first: the stages that shape the product (brief, architecture, UX, domain, specs) ask theirs before writing, four per prompt and as choices, in as many rounds as it takes; what you decline to answer, the agent decides and records. Then, given permission up front ("build it end to end, you can push"), the whole loop runs on its own: issues, parallel development, CI watching and fixes, closing, versioning, release and docs. Promotion to `main` and releasing still ask unless that permission names them. The same flow, with every skill linked, is on the [docs site](https://docs.lucasvmigotto.me/ai-gent/#/use/flow).

```mermaid
flowchart TD
    classDef asks stroke-width:3px
    classDef loop stroke-dasharray: 5 5

    init["<b>Start</b> · project:init<br/>brief; one-line README as the initial commit, develop branch"]
    design["<b>Design</b> · project:architecture, backend:domain, frontend:uiux"]
    specify["<b>Specify</b> · project:spec, frontend:spec, backend:spec, qa:strategy<br/>Spec Kit features, the OpenAPI contract"]
    track["<b>Track</b> · repo:sync<br/>an issue per feature, a child per story — one confirmed batch"]
    init --> design --> specify --> track

    subgraph parallel ["Develop in parallel · agents:parallel — a branch and worktree per track"]
        direction TB
        orchestrate["agents:orchestrate · compact:code<br/>strong model plans and reviews, fast builds, small searches"]
        build["frontend:build · backend:build<br/>tests first; each commit refs its issue"]
        run["devcontainer:workflow<br/>run it like CI"]
        orchestrate --> build --> run
    end
    track --> parallel

    land["<b>Land</b> · git:workflow, repo:pr<br/>a PR per branch into develop, merged on the platform"]:::asks
    watch["<b>Watch CI</b> · devsecops:watch<br/>small model, its own context"]
    fix["fix on the branch, push again<br/>at most 3 rounds; else an issue"]:::loop
    verify["<b>Verify</b> · qa:e2e, qa:load"]
    close["<b>Close</b> · repo:sync<br/>items close once on develop"]
    release["<b>Release</b> · promotion PR to main<br/>version, changelog, tag from Conventional Commits"]:::asks
    docs["<b>Document</b> · project:docs<br/>site and llms.txt deployed"]

    parallel --> land --> watch
    watch -- red --> fix --> watch
    watch -- green --> verify --> close --> release --> docs
```

Alongside every step: `secrets:pass` (tokens and passwords never shown), `db:*` (one audited runner), `devcontainer:*`, `devsecops:*`, `repo:issues` and `repo:pr`, `project:status`, `project:recap` and `project:checkpoint`, and the guard hooks. Thick borders ask you (unless your up-front permission covers them).

## Containers

The rules are in `shared/containers.md` and are shared by the devcontainer, devsecops and project plugins.

- **Engines:** Podman first, Docker as fallback, never hardcoded.
- **The `tools` stage** of each module's Containerfile is where agents and CI run every task, through the same recipes (`just test`). The devcontainer for people can be heavier, but it reads its toolchain versions from the same single source.
- **Images:**
  - Docker Hardened Images (`dhi.io`), pinned by digest;
  - multi-stage builds that mount sources and caches instead of copying them;
  - a deny-by-default `.dockerignore`;
  - resource limits on every container.
- Pushes to `ghcr.io` use the workflow's own token, logged in as the repository owner.

> [!IMPORTANT]
> CI needs a `DOCKER_HUB_PAT` secret to pull hardened images from `dhi.io`. Its username comes from the `DOCKER_HUB_USERNAME` variable, which defaults to the repository owner. Locally, log in once with `podman login dhi.io` (or `docker login dhi.io`).

## Databases

Every `db:*` skill reaches a database only through `plugins/db/scripts/dbrun.py`, which enforces `plugins/db/references/safety.md`.

- **Remote databases** are production, staging/homologação, shared development, or anything not proven local. They get `SELECT` only, with timeouts, row caps and cost guards.
- **Local databases** are only this repository's own database containers, running on this machine and reached through the container's own network.
  - A write needs a recorded plan, your confirmation and a backup, and can be restored.
- **Results are masked by default** (names, emails, CPF/CNPJ, phones, cards, secrets) and revealed only when you ask.
- **Every statement is logged before it runs**, outside the repository.

> [!IMPORTANT]
> `dbrun` never executes a write on a remote database, in any environment. A change to one is written as a script, for a person to review and run.

> [!CAUTION]
> A local container restored from a production or staging dump is writable, but its rows are still real personal data. Masking and the logging rules apply exactly as for the source.

Connection profiles live in `~/.config/ai-gent/db/`, mode 600: `connections.toml` (profiles grouped in families that share an account and its password) and/or `connections.env`, format in `plugins/db/references/connections.md`. They hold no passwords by default: `dbrun` reads each one from pass (`ai-gent/db/<family>` or `<profile>`, or `pass:<entry>`), and a plain-text password is the last resort, flagged by `dbrun profiles` and moved into pass by `dbrun secrets migrate <PROFILE>` or `--all`. Oracle profiles take a service name or a SID. A running database container of the current project is discovered automatically as `local:<service>`.

## Platforms and secrets

Credentials live in [pass](https://www.passwordstore.org/), the standard Unix password manager, under `ai-gent/<area>/<name>` (`AI_GENT_PASS_PREFIX` replaces `ai-gent`). The rules are in `shared/secrets.md`, shared by the `secrets` and `db` plugins.

- **pass first, a plain-text file last.** Database passwords come from `ai-gent/db/<profile>`; platform tokens from `ai-gent/github/pat`, `ai-gent/azure-devops/pat`, `ai-gent/gitlab/pat`, `ai-gent/bitbucket/token` and `ai-gent/jira/token`.
- **The agent sees names only.** You add a secret in your own terminal (`pass insert ai-gent/db/shop-dev` prompts without echo); only the runner that needs it (`dbrun`, `reporun`) decrypts it, when it uses it, and redacts it from every message and log.
- **Specs on the tracker.** On request, `repo:sync` mirrors each Spec Kit feature as an item and each user story as a child item, recorded in `specs/NNN-*/tracker.md`. From then on the pipeline keeps them in step (rule 10 in `shared/pipeline.md`): stages sync at their hand-off, story branches and `Refs` footers use the recorded refs, and items close at Verified once the work is on the integration branch (`reporun chain` finds it: `develop`, else `main`/`master`). Every sync is one batch, confirmed once.
- **CLI first, REST as the fallback.** `repo:*` skills reach the platforms through `plugins/repo/scripts/reporun.py`: the platform's own CLI (`gh`, `az` with the `azure-devops` extension, `glab`, `jira`) when it's installed, with the token in that process's environment only; its REST API otherwise (always for Bitbucket). Reads run freely; every change (create, comment, transition, approve, merge) needs `--write`, which the `repo` guard turns into a question.
- **The `secrets` guard hook** denies anything that would show a value (`pass show`, `pass -c`, `gpg` on the store, …) and `pass insert` by the agent ([Guard hooks](#guard-hooks)).

## Guard hooks

Five plugins install `PreToolUse` hooks in Claude Code. They enforce their rules mechanically, not just as instructions. They load in a new session after `setup.sh`.

| Hook | Blocks | Asks first |
| --: | :-- | :-- |
| `git` (`plugins/git/hooks/guard.sh`) | `--no-verify`, `Co-Authored-By` trailers, `push --force` without a lease | pushes; commits or merges on `main`/`master` or `homolog`/`staging`; commits on `develop` (merges into it pass); `branch -D`, `reset --hard`, `clean -f`, `commit --amend`, history rewrites, `gh pr create` |
| `db` (`plugins/db/hooks/guard.sh`) | direct database clients (`psql`, `mysql`, `sqlcmd`, `sqlplus`, `sqlite3`, `mongosh`, …) running SQL that writes; restore tools; any tool or command whose target is a credentials file (text that merely names one is fine) | any other direct client use |
| `secrets` (`plugins/secrets/hooks/guard.sh`) | a `pass` command that shows, copies or searches a value (`show`, a bare `pass <entry>`, `-c`, `-q`, `edit`, `grep`, `generate`, `otp`), `pass insert`, `gpg` on the password store, `pass-run` with an `ai-gent/db/` entry or with a command that prints its environment | `pass rm`, `mv`, `cp`, `init`, `git`; any command that mentions the pass allowlist file (`pass-allow`) |
| `repo` (`plugins/repo/hooks/guard.sh`) | — (`reporun` itself refuses token-printing CLI commands, other hosts and writes without `--write`) | every `reporun … --write`: a change to an issue, work item or pull request |
| `containers` (`plugins/devcontainer/hooks/guard.sh`) | any `prune` through `podman`, `docker`, `nerdctl`, `buildah` or `$CONTAINER_ENGINE` (system, image, volume, builder, …, even filtered); `rm`/`rmi`/`volume rm` with `-a`/`--all`; a removal fed by an unfiltered `-q` listing (removal by ID, `name=` or `label=` passes) | — |

> [!NOTE]
> **Personal allowlist for `pass show`.** List entries in `${XDG_CONFIG_HOME:-~/.config}/ai-gent/pass-allow` (or the file `$AI_GENT_PASS_ALLOW` names), one rule per line (`work/vpn` for one entry, `team/` for everything under it, `#` comments), and the `secrets` guard lets the agent run `pass show <entry>` for those, and only that: no flags, never a bare `pass <entry>`, never an `ai-gent/db/` entry. Without the file the guard denies as above and its message says where to list the entry. A Bash command that mentions the file is asked first; Write and Edit calls are outside the hook and fall under Claude Code's own permission prompts. Details: `shared/secrets.md`.

> [!NOTE]
> **Autonomy grant.** For a hands-off run you create `.ai-gent/autonomy` in your own terminal with `ai-gent autonomy grant` (`--for 4h` or `--until <local time>`, `--actions push,pr,merge,issues`, `--branches`; it asks when run bare and needs a real terminal, so an agent cannot run it; `ai-gent autonomy show` and `revoke` read and remove it) and, until it expires, the `git` and `repo` guards stop asking for a push of a work branch or `develop`, `gh pr create --base <covered branch>`, a PR merge and issue create, comment and edit. Nothing above `develop` is lifted: `main`, `homolog`, `staging`, tags, releases, history rewrites, `--force` and the denies stay as they are, and `reporun` refuses a merge whose base the grant doesn't cover. The guards deny an agent writing the file or running `grant` and `revoke`. `merge` and `issues` are lifted for GitHub only today. The OpenCode guard plugin and the Rust evaluator read it the same way; OpenCode's native `permissions` ask rules (below) still apply and must be removed for a hands-off run. Details: `plugins/git/skills/workflow/references/autonomy.md`.

> [!NOTE]
> **Shadow mode.** When the `ai-gent` binary is installed (a package install has it as `bin/ai-gent`; otherwise the first `ai-gent` on `PATH`), each guard hook, after printing its own decision, hands the same event to `ai-gent guard --shadow` in a detached process. The binary only compares its decision with the shell guard's and appends one record (no command text) to `${XDG_STATE_HOME:-~/.local/state}/ai-gent/guard-shadow.jsonl`; `ai-gent guard shadow-report` summarises it. The shell guard still decides: nothing is blocked or allowed differently, the hook never waits for the binary, and it is silent when the binary is missing or fails. Set `AI_GENT_NO_SHADOW=1` to turn the call off.

> [!NOTE]
> opencode doesn't run Claude Code hooks. `setup.sh` offers to add native V2 `permissions` rules **and** an OpenCode V2 guard plugin (`opencode/guard/`) that enforces the same git, db, secrets and repo guards — including `ask` decisions and the current-branch check, which a shell pattern cannot express. A parity test keeps the plugin's rules identical to the shell guards'. The rules are appended after your own, so they win; the last matching rule counts:

> ```jsonc
> "permissions": [
>   { "action": "shell", "resource": "git push*", "effect": "ask" },
>   { "action": "shell", "resource": "git commit*--no-verify*", "effect": "deny" },
>   { "action": "shell", "resource": "git branch -D*", "effect": "ask" },
>   { "action": "shell", "resource": "git reset --hard*", "effect": "ask" },
>   { "action": "shell", "resource": "gh pr create*", "effect": "ask" },
>   { "action": "shell", "resource": "psql*", "effect": "ask" },
>   { "action": "shell", "resource": "mysql*", "effect": "ask" },
>   { "action": "shell", "resource": "sqlcmd*", "effect": "ask" },
>   { "action": "shell", "resource": "sqlplus*", "effect": "ask" },
>   { "action": "shell", "resource": "sqlite3*", "effect": "ask" },
>   { "action": "shell", "resource": "pg_restore*", "effect": "deny" },
>   { "action": "read", "resource": "~/.config/ai-gent/*", "effect": "deny" },
>   { "action": "edit", "resource": "~/.config/ai-gent/*", "effect": "deny" },
>   { "action": "shell", "resource": "pass show*", "effect": "deny" },
>   { "action": "shell", "resource": "pass insert*", "effect": "deny" },
>   { "action": "shell", "resource": "pass edit*", "effect": "deny" },
>   { "action": "shell", "resource": "pass -c*", "effect": "deny" },
>   { "action": "shell", "resource": "*reporun*--write*", "effect": "ask" },
>   { "action": "shell", "resource": "podman *prune*", "effect": "deny" },
>   { "action": "shell", "resource": "docker *prune*", "effect": "deny" }
> ]
> ```
> Plus a `plugins` entry for the guard plugin and one `skill` deny per plugin skill's short name.

## Claude Code mods

Some plugins also ship a Claude Code hooks module (`hooks/register.tsx`, named under `modules` in `hooks/hooks.json`). It adds to the session what a skill can't: something kept in view, or a question at the right moment. A mod is an extra layer only. The skills, scripts and guard hooks above stay the record and the authority, and the other agents work without it. A mod loads with its plugin through the same `setup.sh` link, and Claude Code reloads it when its files change. Each one can be turned off in `/config`.

| Plugin | Shows | Asks first | Options |
| --: | :-- | :-- | :-- |
| `project` | the holds in `.ai-gent/checkpoint.md` (`project:checkpoint`) in a band above the prompt, with a note when the file is older than the last commit; and a **pipeline pane** (`/pipeline-pane`, opened by itself when `specs/README.md` exists on a surface that can dock it): the artifacts of `shared/pipeline.md` as present, missing, to review (an upstream artifact was committed later: a signal from commit dates, not proof it is out of date) or not applicable (a `specs/README.md` `## Applicability` row with a reason, shown as `– N/A` and never a gap), a stage strip chained with arrows, each feature's statuses, the open `[NEEDS CLARIFICATION]`, `[UPSTREAM GAP]` and `[ASSUMPTION]` markers, and a hint at the next stage, redrawn as the files change and drawn as a dashboard (a `LIVE` or `STALE` badge from the poll, an attention-first summary of features, implemented, ready and blocked with a Blockers list only when something blocks, a Next action that says why and where and fills its command or says none exists, expandable stage readiness, an artifacts table, a feature matrix and progress bar; `pipelineLayout: compact` keeps the plain line list; `project:status` stays the full report); and a **hand-off nudge**: one toast, never repeated, that the checkpoint is N commits behind and to run `/project:checkpoint`, when the context passes `handoffNudgeContextPercent`, before a manual `/compact`, or (only when `token_report.py` sits beside the plugin and `.ai-gent/budget.yaml` exists) when a usage cap has under `handoffNudgeCapPercent` left; a **workspace line** above the prompt that folds the quiet bands of `git`, `repo` and `devcontainer` (passing or running CI, the next release, container leftovers, a branch behind its remote) into `Workspace: ✓ CI passing · Release 2.23.0` and a `⚠` warnings line, with a Details button; the Details button is always drawn, with the model and effort of the last request at its right (`Opus (high)`, shown from the first request on) and `Nothing to report` when it opens on no rows; holds, failed CI and low disk keep their own bands (`workspaceLine`); a **usage-limit bar** (on by default) on the prompt's hint line, the account's five-hour window `◷ ██████░░ 41% ↻ in 4h 12m` with the seven-day percent beside it on a wide pane (a `⚠` from 75 percent used and a `✖` from 100 minus `handoffNudgeCapPercent`; `usageMeter`, pushed by the engine's `session.measure`, no polling; drawn only where the engine reports the windows), and a **context meter** (on by default) `◐ ████░░░░ 43%` from `handoffNudgeContextPercent` that stands in on the hint line with no five-hour reading and, with the week limit, is a row in the workspace line's Details (a critical one also shows while Details is closed) (`contextMeter`, read at turn end); and a **next-stage toast**: once per turn, after a pipeline artifact is written or a `[NEEDS CLARIFICATION]` is added, the stage the pane recommends and why (a brief alone truthfully gets `/project:status`), a hint only; both toasts write nothing; and a **guard log**: `/guards [N]` lists the last N decisions (default `guardLogLimit`) of the git, db, secrets, repo and devcontainer guards, newest first, with the entries that fired most, as counts only, headed by one read-only `autonomy:` line from the repository's grant file (`autonomy: push pr merge issues on develop dev, until 2026-11-08 18:00 UTC (in 5h)`, `autonomy: none`, `none lifted` or `expired`; the mod never writes the file), and `/guards-pane` docks the same list (never opened by itself); it reads the session's guard log the guards write (verb only, no command line) and changes no decision; and a **workers pane** for delegated work (spec 041): `/workers` lists the delegation workers and `/workers-pane` docks the list (never opened by itself, text where no pane can dock) with one row per dispatch of every kind, tagged `sub` (a subagent of this session, from the engine's agent list, its description hidden unless `workersShowDescription`), `prof` (a headless session of another Claude profile) or `ext` (another code agent such as Codex), the last two from their status files, so a dispatch started by hand must be registered with `ai-gent delegate mark` (agent, role, tasks, state, elapsed, last-event age, supervisor verdict, worktree) and a header of worktree slots against the cap (`max_parallel` of `.ai-gent/parallel.yaml`; past the cap the meter keeps growing and the slots over the limit are `[!]` cells, with `N over the limit`, in the error colour, spec 042) and the usage meters, a row opening to its verdict, event count and the delegation log's cost; a failed or stalled worker shows under ATTENTION only, where the status files do not say why nothing runs or why a worker failed the pane says `not recorded` (spec 044); the pipeline pane gets one `Workers: 2 running · 1 done · slots 1/3` line, marked for a stalled or failed worker and absent with no workers; it reads only the agent list, `.ai-gent/delegate/<track>/status.json`, `.ai-gent/delegation.log` and the cap line, never a prompt, brief or credential | `git push`, `git merge`, `git tag <name>`, `gh pr merge` or `gh release create` while the checkpoint lists a hold, naming the holds | `holdsBand`, `holdsGate`, `pipelinePane`, `pipelinePollSeconds`, `pipelineLayout`, `pipelineAscii`, `pipelineMaxRows`, `bandCap`, `bandsCommand`, `workspaceLine`, `contextMeter`, `usageMeter`, `chromeAscii`, `handoffNudge`, `handoffNudgeContextPercent`, `handoffNudgeCapPercent`, `nextStageToast`, `guardLogLimit`, `guardsPane`, `workersPane`, `workersPollSeconds`, `workersMaxRows`, `workersShowDescription`, `workersLine` |
| `git` | a **band** above the prompt when local `main` or `develop` lag their remote-tracking branches, as after a release (`main is 1 behind origin/main (release 2.21.0) — git pull --ff-only on main before the next commit`), or have diverged (it points to `git:workflow` and never suggests a pull); the update notice as a line for the person (the SessionStart hook's `systemMessage`) as well as for the model; a **release readiness band** on `develop` or `main` (`next release 2.23.0 (minor, since 2.22.0) · N plugins bump — /release-preview for the plan`) from `scripts/release.py --dry-run --json`, run once per HEAD and merged-tag list, `info` priority, with a Hide button; and `/release-preview`, which prints `scripts/release.py --dry-run` and never releases. It never fetches, pulls, commits or tags: it reads what the last fetch left, and says how old it is | — | `hygieneBand`, `releaseBand`, `sessionToasts`, `releasePreview`, `bandCap`, `bandsCommand` |
| `project`, `git`, `repo`, `devcontainer` | **band priority**: at most `bandCap` (default 2) bands draw above the prompt (bands folded into the workspace line do not count), chosen by declared priority (`hold`, `failure`, `normal`, `info`; a hold is never hidden), with one dim `+N more band (/bands)` line, and `/bands` lists every active band | — | `bandCap`, `bandsCommand` (per plugin) |
| `repo` | a **CI watch band** above the prompt after a successful `git push` on GitHub: that commit's runs with a mark each (`CI for 3a9f1c2 on develop: Docs CI ⏳ · check ✓`), refreshed by a bounded back-off (30 s, 60 s, 120 s, stopping after 15 minutes), `failure` priority while a run failed, and one toast per failing run pointing to `/devsecops:watch`. Read only, through `reporun cli github -- run list --commit <sha>`; silent unless `gh` is signed in, and when the token is in pass only with `ciBandUsePass` on (reading it may raise a pinentry prompt) | — | `ciBand`, `ciBandPollSeconds`, `ciBandMinutes`, `ciBandUsePass`, `bandCap` |
| `devcontainer` | the report `leftovers.sh` prints at session start (this project's leftover containers, images, volumes; a low disk) as one line for the person (the SessionStart hook's `systemMessage`) as well as for the model; a **container and disk band** above the prompt from `leftovers.sh --json` (disk first, then dangling images, volumes of gone worktrees, buildah working containers), read at session start, after container builds, runs and removals and at most every `containersRefreshSeconds` after a turn; and `/containers`, which prints the full report. Report only: nothing is removed | — | `leftoversToast`, `containersBand`, `containersRefreshSeconds`, `containersCommand` |
| `agents` | a **status line** during an `agents:orchestrate` run: the cards in flight with their Tokens cell (`004-us1-core ~420k/391k`) and what the session and week caps leave with how long that lasts at the current pace (`session left 3.10M (~2h10m) · week left 22.00M (~15h)`), a `⚠ shrink` or `⚠ stop` mark, a toast when the wave stops fitting, a card passes its projection (a stop also notifies) or a cap's ETA falls under 30 minutes, a toast when a card lands with what it cost against its projection (`004-us1-core landed: used 391k vs ~420k projected (-7%)`, with a pointer to what to fix for a miss of 25% or more) and one counting the wave when its last card lands, and `/tokens` for the full `token_report.py budget` text. `/cards-pane` opens a **pane** of the run's cards (state, branch, Tokens cell), the state changes the mod saw while it was open and, on Measure, each card's span on a shared axis with the peak parallelism (from `token_report.py tasks --dry-run --json`, read-only); it never opens by itself and prints as text where no pane can open. `/worktree-board` opens a **pane** of the `.worktrees/<branch>` worktrees (`↑ahead ↓behind` with a one-line legend, uncommitted changes and, with `gh` signed in and a GitHub origin, the pull request and its checks, a failing check said once per row, a `wt.py remove <branch>` hint on a merged one; a row opens on press to its full branch, path, divergence, pull request and checks) from `wt.py list --json` and one `gh pr list`, refreshed while it is open and after a Bash call that runs `wt.py`, `git commit` or `git merge`; a read that fails keeps the last rows and says `local: cached` or `GitHub: cached, read failed at <time>; last good <time>`; read-only (spec 044). `token_report.py` still measures and judges; the mod writes nothing | — | `tokenStatus`, `tokenRefreshSeconds`, `tokenBurnRate`, `tokenEtaWarnMinutes`, `cardCostToast`, `cardCostHintPercent`, `cardsPane`, `cardsPollSeconds`, `worktreeBoard`, `worktreeBoardSeconds`, `worktreeBoardRemoteSeconds`, `worktreeBoardAscii` |
| `git`, `db`, `secrets`, `repo`, `devcontainer` | when their **guard** denies or asks (see [Guard hooks](#guard-hooks)), the guard itself adds a line for the person with what the command would do and what to do instead (`systemMessage`), and on a deny one line of context for the agent with the alternative; the reason stays verbatim. Each guard also appends a bounded, verb-only row (no command line) to the session's guard log, `<state dir>/ai-gent/guard-log/<session>.jsonl` (`~/.local/state` by default, `AI_GENT_GUARD_LOG_DIR` overrides), that `/guards` reads. The words and rows come from `shared/guard-words.json`, the same in the binary, the shell fallback and the OpenCode plugin | — | `guardUx`, `guardLog` (per plugin) |
| `secrets` | a toast when it **masks** a credential pasted into a prompt, a slash command's arguments or a skill's body before it is recorded or sent: the kind, and the `pass insert` to run instead | — (a prompt that looks like it holds a credential is held back if masking itself fails) | `secretMask`, `maskAssignments` |
| `secrets` | a toast when a tool's **result** holds a credential (a key, a token, a private key, a URL password): the tool, the kinds and counts, and to treat it as exposed, rotate it and keep the new one in pass; for `Bash` and `WebFetch` the value is also replaced by a placeholder in the row Claude reads and the transcript keeps (the screen may still show it for an instant), other tools are left as they returned | — (any failure stores the row as received, with a loud toast) | `secretOutputWarning`, `secretOutputRedact`, `secretOutputTools` |

## Layout

```txt
plugins/<name>/.claude-plugin/plugin.json
plugins/<name>/skills/<skill>/SKILL.md          a plugin skill                    → /<name>:<skill>
plugins/<name>/skills/<skill>/references/       files one skill reads on demand
plugins/<name>/references/                      files a plugin's skills share
plugins/<name>/hooks/                           guard hooks (git, db, secrets, repo, devcontainer)
plugins/<name>/skills/<skill>/scripts/          tools one skill runs (compact:code: compact.py)
plugins/<name>/scripts/                         tools a plugin's skills run (db: dbrun; project: sessions, repo_state)
plugins/<name>/evals/                           trigger and behavior evals
skills/<name>/SKILL.md                          personal skills (skill-docs)     → /<name>
shared/                                         pipeline, container, release and code-reading rules, symlinked into plugins' references/
opencode/guard/                                 the OpenCode V2 guard plugin, its rules and parity test
rust/                                           the `ai-gent` binary (Cargo workspace; not a plugin) and its test fixtures
shared/guard-fixtures/                          guard cases every implementation (shell, OpenCode, binary) must decide the same
scripts/                                        check.sh, release.py, dev-bin.sh, package.py, run-evals.py, sbom-from-bunlock.py, opencode-config.py, test-dbrun-engines.py and the tests
.github/workflows/                              check (pull requests), release (pushes to main)
```

## Development

Conventions for editing skills and plugins are in `AGENTS.md` (also available as `CLAUDE.md`).

**Checks.** Run `scripts/check.sh` before committing; CI runs the same script. `--quick` skips the installer tests and `--quiet` prints only failures and the final line (use it inside an agent's loop).
- **Metadata:** skill names and description budgets (400 characters, since every session loads them), and plugin manifests.
- **References:** `plugin:skill` references, relative paths and symlinks.
- **Scripts:** shell scripts through shellcheck.
- **Tests:** the Rust workspace (`cargo fmt`, `clippy -D warnings`, `cargo test --locked`, run when `cargo` is available), the shared guard fixtures against the shell guards, the parity fixtures of the ported tools, the git, db, secrets and repo guards, `dbrun` (its statement classifier, masking and SQLite end-to-end paths), `reporun` (remotes, read/write classification, auth headers against a local stub), the project scripts (`sessions.py`, `repo_state.py`), `compact:code` (with a pinned Pygments, `PYGMENTS_VERSION`, fetched through `uv`), the OpenCode guard rules (in parity with the shell guards, run with `bun` or `node`), the release script, and the installers in a throwaway `HOME`.
- **Options:** `--quick` skips the installer tests. Shellcheck runs at a pinned version (`SHELLCHECK_VERSION`) through `uvx` or `pipx`, so a local run and CI agree.

**Database engines.** Before pushing a change to `dbrun`, run `scripts/test-dbrun-engines.py` (`--engine <name>` for one). It tests `dbrun` end to end against real PostgreSQL, MySQL, MariaDB, SQL Server and Oracle containers, one at a time, capped at 2 GB of RAM; the images (about 5.5 GB) are pulled once. It isn't part of CI.

**Contributing from a checkout.** Work in a clone of the repository and run `./setup.sh` from it: the agents' links point at the checkout, so edits to skills take effect live. The `ai-gent` binary is not in a clone; run `scripts/dev-bin.sh` to put it in `bin/` (it builds `rust/` with `cargo`, or downloads the release binary matching the newest tag and verifies it against `SHA256SUMS`; `--build` and `--download` force one), then re-run `./setup.sh` to link it into `~/.local/bin`. There is no Python or shell fallback for a missing binary: `setup.sh` in a checkout without `bin/ai-gent` says to run `scripts/dev-bin.sh`.

**Evals.** `claude plugin eval plugins/<name> --runs 1 --ablation none` runs a plugin's trigger cases. They check that a request loads the right skill and not its neighbor.

> [!NOTE]
> Eval runs cost real tokens, so they aren't part of CI.

Behavior cases that need a shell also need `--scaffold --allow-tools Bash` and the eval sandbox's dependencies (`bubblewrap`, `socat`).

**Releases are automatic.** Every push to `main` runs the checks. Then `scripts/release.py` decides from the Conventional Commits since the last tag:
- `feat` → minor;
- `fix`, `perf` or `refactor` → patch;
- `!` or `BREAKING CHANGE` → major;
- anything else → no release.

A release:
1. bumps the versions of the plugins that changed;
2. turns `CHANGELOG.md`'s `## Unreleased` into the release entry, or generates one;
3. commits `chore(release): X.Y.Z` and tags `X.Y.Z`;
4. publishes a GitHub Release.

> [!TIP]
> Preview the next release with `python3 scripts/release.py --dry-run`.

The projects the skills set up work the same way: `devsecops:pipeline` gives each a `scripts/release.py` (single-version template, or this repository's script for several versioned packages), a `CHANGELOG.md` with `## Unreleased` and a release job on pushes to the default branch, rendered for GitHub Actions, Azure Pipelines, GitLab CI, Bitbucket Pipelines, Forgejo/Gitea Actions or Jenkins (`shared/release-platforms.md`). Nobody tags by hand; `scripts/release.sh` is the fallback when CI cannot push.

> [!IMPORTANT]
> The bot pushes the release commit and tag straight to `main`, so branch protection must let `github-actions[bot]` push. After each release your local branch is one commit behind: run `git pull --ff-only` before new work.

## License

Copyright (C) 2026 lucasvmigotto. Licensed under the GNU General Public License v3.0 or later (`GPL-3.0-or-later`); see `LICENSE`.
