# E1: private full core evidence capture

> Current-status pointer added 2026-12-08: strict D1, retirement and public-host
> allocator acceptance are closed through #282, merged `2381b8aa`. Pending
> route-gate statements below describe this dated slice; tests remain regressions.
> [Paged R3c](2026-12-08-paged-immutable-revision-handoff-contract.md), R4/R5 and registry/release gates remain separate.

Coordinator authorizes this independent slice after #230 merge 5f02a124.
The [approved evidence contract](2026-12-01-owned-core-evidence-contract.md)
requires complete PacketInfo capture from actual CorePacketSource, preserving
all raw evidence without core owners. The provenance answer remains pending;
this slice creates no host summary/discard/archive policy or public B1c API.

Tests/design first. A private OwnedCoreEvidence contains only the full cloned
PacketInfo from pinned core 0.3.0, audited in the contract as fixed inline and
without nested heap/block credits. Derive PacketFacts from that retained info;
store no second facts copy. No Clone/Default/from_parts or public constructor.
Debug is metadata-only. Re-audit representation/Clone/charges before pin changes.

Capture requires the actual CorePacketSource and a borrowed live
BudgetReservation. The token ensures an enclosing reservation exists; its
amount and final inventory remain the enclosing caller's responsibility, not
an authentication or eligibility proof. Capture itself is unadmitted: no
separate debit/commit or standalone snapshot publication. The enclosing caller
must reserve its full inline/peak, call capture, then commit before publication.
Private tests exercise that real order under a larger charged test owner.

Keep a temporary reference to the actual PacketInfo through the private builder
seam. Validate ptr-equality to the receiving source and independent equality of
all known fields: original header, offset, ranges (including checksum state),
secondary readings, recovery bytes and admission. A substituted equal-bytes
foreign source and independently corrupted fields refuse before publication.
Scalar equality alone cannot reveal an unreported foreign source; this checks
the association the seam actually carries, not cryptographic authentication.

Real core readers produce the fixtures. Pin Absent/NotChecked/Verified/Mismatch,
all checksum widths, byte/word/neither-valid secondary evidence, raw reserved
readings and unknown header codes. Preserve WithinSoft/StreamOptIn/NextHeader/
ExactEof admission, nonzero offsets and recovery counts. Captures survive
packet clear/reuse and reader/pool drop; fixed prepaid test-owner slots retain
no payload credit. Assert Send+Sync+'static, exact inline inventory, full-charge
refusal before a panicking builder, failed-build rollback, prior owner intact,
explicit release/retry and bounded Debug. No fake PacketInfo struct literals.

No public API is added. This normally compiled private kernel has a localized
unused-entrypoint allowance until the reviewed enclosing core-receipt path uses
it. Functional tests do not claim that coupling, source-piece projections,
record/revision identity, phase closure, field validity or usable N exists.
The first public B1c/E3 slice still has the HARD committed untimed alloc/realloc
counter gate in a separate tests/ integration crate, without changing library
forbid(unsafe_code), adding a hidden hook or a dev-dependency. Whole-host Q9 and
host provenance remain separate gates. Registry artifacts and publication pins
are unchanged; no new requirement marker or semantic interpretation is added.

## Validation

Tests/design first at `89eee60d`; draft #231 opened before implementation
follow-ups. MSRV 1.85 full workspace/all features: **690 passed**, including
147 library tests. Stable Clippy (all targets/features) and rustdoc with warnings
denied, formatting, trace freshness, whitespace and all 367 relative Markdown
file links in changed documents pass. No local i686 or allocation-counter claim.

All **14 compiled mutants were killed**, each running the full library and
core_source/paired_spans/owned_setup integration targets without positional
name filters. They remove pointer identity or each known top-level field
comparison, replace ranges/admission equality with partial checks, filter
checksum/secondary failures, reset facts offsets or corrupt Debug metadata.
The final foreign-source fixture clones that source's actual equal-content
PacketInfo as well as carrying its reference. Mutated source was restored.

Private capture is functional but staged: its larger enclosing owner exists
only in the tests here. The real mapped core-receipt owner must call this kernel
beneath its complete reservation/peak and commit before exposure; this PR does
not claim that integration. No public export, source disposition, new binding,
registry artifact, dependency, workflow or requirement marker changed. The
pending provenance question and HARD first-public allocation-counter gate are
carried forward unchanged. The library unsafe-code prohibition is unchanged.


## Independent review and next factoring

#231 independently APPROVED at 7080efab and merged 864ded42. CI 46568763336
passed 12/12; CodeQL 46568757969 passed 3/3. The reviewer killed 15 of 16
mutants; comparing secondary integrity by stored alone survived as a private-
seam-only nit. The next slice adds individual byte_sum/word_sum/reserved
corruptions and reviews the [concrete receipt transaction](2026-12-01-core-receipt-transaction-contract.md).
Its source-bound capture handoff, actual payload slot sizes and prepaid
no-text paths must be implemented under one enclosing operation before core
receipt coupling can be claimed. Host policy and the public counter gate remain.
