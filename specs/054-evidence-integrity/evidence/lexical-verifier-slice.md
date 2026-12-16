# Lexical verifier slice — 2026-12-16

The existing `delegate verify-sources` command now reports versioned lexical evidence separately from semantic assessment. Negated or merely co-occurring terms cannot certify support, refutation, task completion or acceptance. Exact source/claim digests, observation time and explicit unknown/unavailable values accompany bounded retrieval.

Compatibility: this slice preserves the existing command flags and exit statuses (0 for all terms present, 4 for other lexical outcomes, 1 for invalid input). `data.schema_version=1` describes the lexical result, not opt-in implementation of the proposed common protocol envelope. The generic v1 exit table and future inventory/evidence operations remain design targets. No story or whole-feature qualification is advanced by this slice alone.

Unix file loading uses handle-relative no-follow traversal; Windows implementation and outstanding native qualification are described in `windows-loader-decision.md`. Claims, source counts, source/path identifiers, retrievals, term candidates and serialized output are bounded. HTTP helpers have bounded reads and termination/reaping deadlines. Unavailable sources remain explicit.

The original Unix implementation received independent review. Fourteen focused core regressions and pinned format/Clippy pass after the Windows extension. A fresh read-only review of the parent-authored Windows extension found no containment blocker after inspecting handle-relative opens, reparse checks, reserved-device handling and exact dependencies. Root ancestor resolution remains a trusted-root boundary. Full repository gate results and Windows runtime evidence must be recorded separately before claiming qualification. Actual producing-agent token usage is unavailable and is not estimated.

The full uninstrumented `scripts/check.sh --quiet` passed on 2026-12-16 using a private TMPDIR; log `/tmp/ai-gent-lexical-full-check.log`. Native Windows runtime CI remains required before merge.

Initial PR #467 native Windows CI caught a root spelling regression: CLI canonicalization changed the selected root to a Windows verbatim path while absolute source arguments retained their original spelling. The fix preserves the explicit root spelling; directory-handle containment and no-follow source traversal remain enforced. The existing absolute-source CLI regression exercises this case on both Windows architectures. Initial failed CI remains recorded; qualification requires the corrected head to pass.

The initial macOS CI compile also caught the FIFO fixture using `rustix::fs::mkfifoat`, which is not exposed on macOS. The fixture now invokes POSIX `mkfifo`; macOS x64 all-target cross-compilation passes. Linux core14, CLI11 and all-target lint pass after both portability fixes. The initial Linux CI repository job was cancelled at its ten-minute limit during Rust tests; its available log contained no failed assertion. Corrected-head CI is still required.

The corrected slice passed `scripts/check.sh --quick --quiet` using external disk scratch on 2026-12-16, plus focused core/CLI tests. The initial slice full gate remains recorded above; the corrected final full gate is required separately before merge.
