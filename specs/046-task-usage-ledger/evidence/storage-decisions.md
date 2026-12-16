# Storage implementation decisions — 2026-12-16

Status: selected technical direction for the next implementation cards, independently reviewed, with executable proof still required. The owner authorized completing the remaining program. This record changes proposed implementation direction; it enables no storage-v2 writes, metadata deletion or new assurance claim.

## Bounded manifest retention

Retaining every per-append manifest cannot fit 100k independent commits inside the existing 4,096-manifest/64 MiB bounds. Select a bounded retained set: current manifest, its immediate predecessor, and every manifest explicitly pinned by durable migration/recovery intents. Keep existing count/byte limits; reject exhausted pinned capacity explicitly. A manifest is self-contained for both full logical source streams; the predecessor digest is not a requirement to retain the entire ancestral chain indefinitely. Current HEAD requires its immediate predecessor (except initial generation one); validate its digest and consecutive generation. Retained predecessors and intent-pinned manifests do not recursively require their own intentionally retired ancestors. Missing required predecessors fail explicitly.

Before any pruning implementation, inventory all references in authoritative migration/recovery/rollback and interrupted-operation intents under the existing lock, validate every retained reference, and demonstrate that legacy receipts, current source objects and historical retry responses need raw source-prefix boundaries rather than discarded manifest bytes. Complete manifests staged before HEAD replacement stay protected until a digest-pinned recovery decision resolves their operation. Unknown entries, malformed intents, unrecognized metadata or uncertain publication state block pruning. Never infer an orphan is disposable solely because HEAD does not name it.

Reserve the next manifest, HEAD temporaries and all recovery pins within existing count/byte limits before mutation; protected-capacity exhaustion is explicit. Only verified obsolete manifest metadata may eventually be unlinked, after durable HEAD publication and directory synchronization. Never delete source objects, receipts, imported archives, recovery originals or migration intents through this policy. Interrupted cleanup leaves extra metadata; it must not lose acknowledged source evidence. No automatic rollback is inferred after durable commit. This decision requires retention-selection tests and crash/intent proofs before enabling unlink operations.

## Exact disposable disk index

Select a bounded external-sort index for the first implementation, rather than add an embedded database to core's default dependency set. Current Cargo.lock contains rusqlite 0.41.1 only through the opt-in dbrun SQLite feature. Its presence does not make it a default core dependency. SQLite remains an alternative if the measured index/reducer implementation fails its budgets; review an ADR before adopting it.

The initial index stores exact bounded keys and source locators, never all decoded observation bodies. Generate bounded sorted runs, merge with bounded fan-in, and reject conflicting duplicate identities by exact key/body comparison against authoritative source records. A locator identifies stream/object/sequence/byte boundary; it is not itself authenticated evidence. Use fixed-size offset tables for bounded seek lookup, rather than retain all keys in RAM. Bound run count, entry count, encoded key size, temporary bytes and open descriptors before growth.

Start with operation-private scratch and rebuild from verified sources. Cache bytes never authorize acceptance or replace source/frame validation. Persistent reuse needs a separate corruption/trust review; no cache-only fast path is introduced. Historical retry responses continue to reference their original source prefix and the characterized reducer. Replacing summary/retry semantics requires differential tests, including cumulative/null floors, aliases, UUID conflicts, model/provider/role boundaries and ordered ID arrays.

This primitive does not by itself complete a disk-backed reducer or bound registration state. The next integration must stream the final JSON through bounded spools and retain existing public response order. A successful metadata/index test is not the 100k-event/16-writer qualification.

## Integrity and contention remain measured gates

Keep the five-second lock acquisition deadline and verify actual authoritative source bytes; no metadata-only integrity claim. Measure the 100k release-build workload on the specified reference runner, including 16 writers and competing verified reads. Report first-attempt timeouts and bounded retries explicitly. If strict verification cannot meet acceptance, expose that result and review the architecture; do not silently weaken integrity, remove contention or increase the deadline. No mandatory daemon, external database service or provider billing attestation is introduced.

## Primary-source check

SQLite documents per-connection limits and a maximum database page count; its cache-size setting is a suggestion, not proof of total process memory. These controls would still require application-level accounting and workload tests. Sources consulted 2026-12-16: [SQLite limits](https://www.sqlite.org/limits.html), [SQLite pragmas](https://www.sqlite.org/pragma.html). The existing locked rusqlite version/features are observed in `rust/Cargo.lock` and `rust/crates/ai-gent-dbrun/Cargo.toml`; current-version docs were not treated as proof about the older locked API.


Independent architecture review approved this as a proposed direction. The parent explicitly amended the proposed storage contract's retention paragraphs and bounds to prevent a silent override. Required follow-up proofs include every intent reference, retired-generation-independent UUID/retry reconstruction, uncertain HEAD replacement, reserved staging capacity, count/byte exhaustion and cleanup/lost-ACK crashes. No unlink implementation is enabled by this review.
