# E1: private full core evidence capture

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
