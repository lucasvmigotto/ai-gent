# Remote implementation handoff

**Current integration — 2026-11-25:** PR [#464](https://github.com/lucasvmigotto/ai-gent/pull/464) merged the six recovery/transfer/performance/fixture/reader commits into `develop` at `67cd7e3f3ccd80e3ef32142e0bdb522febe559e7`. Exact-head CI passed all six Rust targets, packaging, repository checks and docs verification/e2e; no waiver or self-approval. The current storage continuation is `feat/usage-segment-files`, adding test-only anchored Unix file loading and reviewed proposed storage decisions. The parallel lexical and disk-index cards are tracked separately; no feature is marked complete from these prototypes. Earlier branch/gate records are historical.

Prepared 2026-11-17. Planning branch: `docs/codex-parity-plan`, base `origin/develop` at 0a61fc4546491d6696fa46a1f2595958f4903ed0. Canonical remote: https://github.com/lucasvmigotto/ai-gent. Publication and exact plan commit are reported by the producing session; verify with `git ls-remote --heads origin docs/codex-parity-plan` rather than trusting a self-referential commit hash inside this file.

## User intent and standing constraints

The owner wants all agreed parity/accounting work specified completely before implementation. Latest tier instruction: “This feature should work in most of all Code Agents, following the idea Tier 1 (Claude + Codex) and others in Tiers 2 and 3”. Include actual multi-model/provider developer/reviewer usage, every attempt/repair/coordination run and mechanically enforced completion receipts. Another agent works at home on 3.0.0; do not collide with or silently expand that release.

Development update 2026-11-18: PR [#462](https://github.com/lucasvmigotto/ai-gent/pull/462) merged the plan and 046 US1 into `develop` at `e0c5ddb09b085ec4a3b366854553c4d4e5ce2b57`. The owner explicitly waived the macOS ARM job cancelled before steps twice and its skipped packaging dependency; those cells remain unqualified. Executed checks passed. No independent GitHub self-approval was submitted.

Ingestion PR [#463](https://github.com/lucasvmigotto/ai-gent/pull/463) merged into `develop` at `87d0861b4323656d24b0d8b05476ba45016f258e` after fresh independent review and all current-head CI passed, including all six Rust targets and packaging; no waiver was needed. Recovery implementation is published on `feat/usage-recovery` at `e0d2d9164a63e74c74021299d1dabb3a9a51c842`, based on that develop tree. Transfer continuation is published as `d924de0` on `feat/usage-transfer`. Current continuation branch: `perf/usage-ledger-indexes`, stacked on that published slice while integration remains separate. The old ingestion remote branch was deleted after merge. The ingestion slice adds 046 US2 ingestion, conservative normalization/deduplication and preregistered shared/unattributed execution scopes. Twelve of 22 feature tasks are complete; feature remains In progress. See `specs/046-task-usage-ledger/evidence/ingestion-slice.md`. Runtime skills/plugins/hooks/shared references remain unchanged. Before editing those, present the proposal and obtain approval under AGENTS.md. Prior PR waiver applies only to #462; it is not a waiver for future CI.

## Resume on another machine

```sh
git fetch origin
git switch -c feat/usage-segment-files --track origin/feat/usage-segment-files
python3 docs/product/agent-parity-plan/validate_plan.py
```

If the local branch already exists, switch to it and use `git pull --ff-only`; do not overwrite dirty work. The office `.worktrees/` folder is ignored, but every required artifact is committed on the remote branch. No dependency on local scratch paths or the private checkpoint.

Then fetch current develop and inspect changes since the pinned base. Reserve feature IDs 046–054 or rename consistently if the home agent has already occupied them. Follow roadmap.md dependencies and file ownership. Implementation branches start from current develop after the planning commit is available through reviewed integration; alternatively create a temporary build branch from the plan branch while explicitly retaining the develop landing target. Do not cherry-pick all docs blindly over a changed index/constitution.

## Prior work to reconcile

`origin/fix/delegate-dependencies` at 7e92b5c712bb7dbe96cd6bcd481f64e642aae004 contains the detailed audit and limited scheduler/completion fix. It was pushed and its full local check passed. It is not merged into this planning branch. 048 needs that code landed or equivalent verified behavior; 050 goes substantially beyond it. Keep the distinction in review.

## First build step

Fetch `origin/perf/usage-ledger-indexes` for the next slice; the old registration remote branch was deleted after merge. Review the ingestion contract/evidence and run tests before resuming. The bounded recovery/snapshot slice adds explicit torn-tail recovery, preserved originals, immutable local snapshots and synthetic failure checkpoints. See `specs/046-task-usage-ledger/evidence/recovery-slice.md`. This continuation adds bounded versioned export/import with read-only dry-run validation and an isolated imported archive; imported evidence does not alter current measured totals. See `contracts/evidence-transfer.md` and `evidence/transfer-slice.md` under feature 046. Next: finish remaining 046 US3 (T007/T017–T019/T008), especially segmented journals, disposable projections, actual crash/failure and scale qualification. The measured replay baseline and correction sequence are in `specs/046-task-usage-ledger/evidence/scale-baseline.md`; the current 64 MiB format cannot fit the planned 100k-event workload. Synthetic boundary failures and local snapshots do not qualify full US3 or 050 accepted completion. Independent review/convergence T010 and QA T020–T022 remain open. Then continue the dependency-ordered program; actual host collectors are 047 and enforced completion is 050. Set SPECIFY_FEATURE=046-task-usage-ledger and SPECIFY_FEATURE_DIRECTORY=specs/046-task-usage-ledger.

Spec Kit infrastructure/templates/constitution are committed; generated local .claude skills are not shipped. A different host can install its matching Spec Kit integration without changing these feature contracts. Do not rely on a checkout-local .specify/feature.json pointer; set the feature explicitly.

## Validation and tracker scope

Run the plan validator and recorded prerequisites, then full scripts/check.sh before each commit. Runtime-specific suites in quickstarts are future targets and do not exist yet. Live/paid host evals were not run by planning. New tracker items/board mutations were not created; program.json contains a ready feature/story batch for separately confirmed repo:sync. No invented issue IDs.

The final producing-session response records check results, commit and push state. Once fetched, use git log/status to establish actual state; this handoff deliberately avoids asserting unobserved future CI results.

Local task graphs deliberately differ from numerical file order because layer tasks are appended after story pointers. Use `task-graph.json`, not a naive T001→T022 loop. `.specify` core scripts/templates are sufficient for prerequisite checks; integration-state manifests are checkout-local.

Validation command evidence and limitations are recorded in `validation.md` after the producing session finishes checks.

Final continuation validation and publication are recorded in `specs/046-task-usage-ledger/evidence/transfer-slice.md`. Process-termination boundaries and limits are in `specs/046-task-usage-ledger/evidence/process-crash-slice.md`. Do not infer power-loss or full-scale qualification from these tests.


Performance continuation: contribution membership/cutoff indexing and single-pass in-memory receipt-prefix hashing are implemented without journal/receipt format changes. Matched debug replay samples and compatibility/review evidence are in `specs/046-task-usage-ledger/evidence/indexed-replay-slice.md`. The 30k sample improved from 17.180 to 9.296 seconds; do not extrapolate a 100k/reference-runner qualification. Next: segmented journals preserving old raw prefixes, bounded-memory decode and disposable verified projections/indexes, including imported archive request guards. Repeated whole-history normalization/cloning across operations still remains. The producing-session response records the pushed commit and final gate.


Historical performance publication gate at `89c49c7`: two full checks failed in the unchanged database-backup fake-engine spawn fixture, despite isolated and workspace-selected target passes. That commit was published for review without a passing full gate. The subsequent fixture descendant and its separate validation are recorded below; do not erase or reinterpret these earlier failures. See `specs/046-task-usage-ledger/evidence/indexed-replay-slice.md` for exact evidence and limits. No test policy was waived.


Backup fixture continuation: `test/backup-native-fixture` is stacked on published performance commit `89c49c7`. It replaces freshly written executable shell stand-ins with a prebuilt Rust example, without production changes. See `specs/046-task-usage-ledger/evidence/backup-native-fixture.md` for test prerequisites and limits. The historical failure cause remains unknown; earlier failed checks remain recorded. Its full uninstrumented `scripts/check.sh --quiet` passed on 2026-11-25; this descendant is locally green. Earlier failures remain historical evidence, not a waived gate. No remote CI or merge is claimed.


Latest planning continuation: `docs/usage-journal-segmentation` includes the native fixture commit `7ea2de2` and the reviewed **PROPOSED** storage-v2 contract (`specs/046-task-usage-ledger/contracts/segmented-journal-v2.md`) and ordered proof/implementation plan (`evidence/segmentation-implementation-plan.md` beside it). No v2 runtime is enabled. Before enabling writes, resolve manifest retention, integrity verification under five-second lock contention, disk-backed exact reduction, historical retry locators and platform replacement durability. Begin with characterization and bounded v1 frame decoding; preserve literal receipt prefixes and old-binary migration fencing. Full uninstrumented `scripts/check.sh --quiet` passed on this planning descendant on 2026-11-25, following the fixture commit’s earlier full pass; no new PR, remote CI, merge or completed task is implied.


Bounded reader continuation: `perf/usage-frame-reader` implements the first v1 raw frame-reading slice on top of `3a57e23`. See `specs/046-task-usage-ledger/evidence/bounded-frame-reader-slice.md`. Registration/observation loads use bounded scans and frame decoding with both-pass size guards, preserving the legacy line boundary and validation ordering. No storage-v2 writes or format changes are enabled. Next characterize remaining whole-history allocations and resolve retention, disk-backed reducer/index and integrity/contention decisions before migration. Full uninstrumented `scripts/check.sh --quiet`, plan validation and diff checks passed on 2026-11-25. The evidence records scope and limits; verify the published branch tip before resuming. No PR or merge is claimed.


Segmented metadata continuation: `feat/usage-segment-view` contains a cfg(test)-only HEAD/manifest structural parser and adversarial tests, described in `specs/046-task-usage-ledger/evidence/segment-metadata-prototype.md`. Production behavior is unchanged. Next: source-byte/logical-stream validation and exact legacy receipt boundary tests, while resolving retention and disk-backed reduction decisions before writers/migration. PR #464 is merged at `67cd7e3`; post-merge Docs CI passed. This continuation starts directly from that develop merge, has 16 passing focused tests, clean pinned lint/format and a passing full uninstrumented repository check on 2026-11-25. See its evidence for scope and limits. No PR for this prototype has been opened.


Source-byte continuation — 2026-12-07: `feat/usage-segment-sources`, based on published metadata prototype `cf023f1`, adds bounded injected-reader source verification and literal cross-segment receipt-prefix hashing. See `specs/046-task-usage-ledger/evidence/segment-source-prototype.md` for checks and scope. Runtime v2 remains disabled. Next implement filesystem-safe object inventory/opening and typed semantic replay, and resolve manifest retention, exact disk-backed reduction and contention before migration/write enablement. Keep whole-feature US3/convergence/QA flags open. Independent review and all 32 focused tests passed, as did pinned lint/format and the controlled full repository check with a private TMPDIR on 2026-12-07. An earlier full run failed only the unchanged publisher fixture; its cause remains unknown and is retained in the evidence as an open reliability investigation. No test assertions or publisher scripts were changed, no waiver applied and no new PR/merge performed. The root QA branch and untracked files were left untouched.


## Remaining-program execution — 2026-12-16

The owner authorized completing the remaining 046–054 program. `feat/usage-segment-files` continues published `0f7f0eb` with a Unix test-only descriptor-relative loader. Independent review ran 36 prototype tests and pinned lint/format successfully. See `specs/046-task-usage-ledger/evidence/segment-files-prototype.md`. The proposed retention contract is explicitly amended after architecture review; `evidence/storage-decisions.md` selects bounded retention and an exact disposable external-sort index, without enabling writers or pruning.

Parallel reservations: `feat/evidence-lexical` owns the existing delegate source verifier and its CLI/tests; `feat/usage-projection` owns the bounded generic index primitive. These are separate branches with independent review and full gates before publication/integration. The full 054 feature remains dependent on ledger/acceptance state; only the read-only lexical correction is independent. No 047–053 capability, paid eval, billing reconciliation, 100k/16-writer result or completed task flag is inferred.

The file-loading card passed its full uninstrumented repository gate on 2026-12-16 with a private TMPDIR; its evidence records scope and remaining qualification gaps. It is published as `feat/usage-segment-files`; no new PR/merge is claimed. The root QA checkout, private checkpoint and untracked issue.md are preserved. Never depend on ignored office worktrees; fetch the published branches and verify their tips.
