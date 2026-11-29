# Budget-admitted document-local name candidates

This slice prepares complete INT-038 collision groups by collecting the
existing diagnostic pattern scan under one memory-A transaction. Owner
2026-11-28 policy applies: shared configurable 512 MiB ledger, atomic refusal,
explicit retry after relief, no automatic buffering/refund/run termination.
It introduces no core, registry, cardinality or record-qualification rule.

A complete allocation-free prepass over one immutable document counts matching
names and name-projection error entries using the reviewed probe/group guard.
Document markers refuse before traversal. Nonmatches stay in original source;
foreign/unprojectable names stay observable error entries, not false keys.
Projection errors require slots but no capture heap. Only demonstrated full
matches authenticate the immutable pattern's segment/index counts. If no name
matches, no capture vectors will be built, so their owned heap is known zero;
this is not treating unknown backing/semantic quantities as zero.

Plan: inline AdmittedNameCandidates + entry_count * size_of NameCandidate +
matched_count * (exact segment slots + exact index slots). NameMatch's inline
payload is already inside each candidate slot, so NEVER add the standalone
capture total again. Source/document backing, caller-held pattern/state and
allocator-private overhead remain separate, not free/released. No RSS or
allocator-transient bound follows.

Reserve the complete plan before collecting slots/captures. Privately allocate
entry slots once with try_reserve_exact, repeat source validation and build
matching captures with exact reservations. Projection errors are retained;
actual allocation/other construction failures abort the entire operation with
source ordinal/cause, dropping private data and restoring prior charge.
Before publication verify observed entry/match counts and reconcile actual
entry/segment/index capacities against the original ledger charge.

Entries retain physical order, every duplicate/raw spelling/value and the
zero-based ordinal among ALL source regions, exactly as the existing streaming
scan. There is no value winner, coalescing, default, semantic absence or usable
field/record inference. The collection is immutable and document-local by
construction; no caller can insert members from another document. It does not
claim qualified-record access, fragment provenance or complete parser coverage.

After actual collection release, the owner explicitly releases its reported
managed_collection_bytes. Drop does not refund. This is direct construction
into charged container slots, not a transfer of separately admitted standalone
captures; those transfer semantics remain separate. Legacy streaming lookups
remain unbudgeted. Hold one external ledger lock throughout construction.

Tests pin literal ordinals/ranges/raw values/errors and input preservation,
all-or-nothing refusal preserving prior data/charge, explicit relief/retry,
empty/error-only collections and hostile metadata. Private fault builders
exercise allocation failure, actual-capacity reconciliation, count mismatch
and integer overflow on native/i686 without large allocations. Actual inventory
is checked against private Vec capacities, not only two agreeing public views.
Whole-group information findings, scalar/record access, registry whole-name-part
'*' and core/Q22 follow separately. No new full L3 marker; trace stays 25/487.
