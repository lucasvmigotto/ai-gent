# Lexical verifier slice — 2026-12-16

The existing `delegate verify-sources` command now reports versioned lexical evidence separately from semantic assessment. Negated or merely co-occurring terms cannot certify support, refutation, task completion or acceptance. Exact source/claim digests, observation time and explicit unknown/unavailable values accompany bounded retrieval.

Compatibility: this slice preserves the existing command flags and exit statuses (0 for all terms present, 4 for other lexical outcomes, 1 for invalid input). `data.schema_version=1` describes the lexical result, not opt-in implementation of the proposed common protocol envelope. The generic v1 exit table and future inventory/evidence operations remain design targets. No story or whole-feature qualification is advanced by this slice alone.

Unix file loading uses handle-relative no-follow traversal; Windows implementation and outstanding native qualification are described in `windows-loader-decision.md`. Claims, source counts, source/path identifiers, retrievals, term candidates and serialized output are bounded. HTTP helpers have bounded reads and termination/reaping deadlines. Unavailable sources remain explicit.

The original Unix implementation received independent review. Fourteen focused core regressions and pinned format/Clippy pass after the Windows extension. A fresh read-only review of the parent-authored Windows extension found no containment blocker after inspecting handle-relative opens, reparse checks, reserved-device handling and exact dependencies. Root ancestor resolution remains a trusted-root boundary. Full repository gate results and Windows runtime evidence must be recorded separately before claiming qualification. Actual producing-agent token usage is unavailable and is not estimated.

The full uninstrumented `scripts/check.sh --quiet` passed on 2026-12-16 using a private TMPDIR; log `/tmp/ai-gent-lexical-full-check.log`. Native Windows runtime CI remains required before merge.
