# Scalar-duplicate evidence into record ambiguity

Authority: owner-signed INT-039/048, retained-cut amendments INT-031/034, and
[independently approved development analysis](2026-11-28-retransmission-development-analysis.md)
(#94 cc416dd; owner accepted all analyses). #183 supplies private-constructed
ScalarDuplicate witnesses, and #181 supplies the complete/ambiguity/cut presence
gate. This slice composes those mechanisms, not an assembler classifier.

One established scalar duplicate forces the ambiguity facet to Ambiguous for
that record, irrespective of previous NonAmbiguous/Unavailable/Ambiguous. Keep
the original completeness facet and retained_cut EXACTLY. This is positive
finding accumulation within the host's classification pipeline, not an override
of contradictory raw/core observations or a cross-revision cache operation.
No follower, raw-value equality or digest result can rescue known field ambiguity.
Actual integrity/digest, R0 consistency and whole-matrix classification remain
separate; no checksum implementation or integrity permission is introduced.

ScalarDuplicate::apply_record_ambiguity takes prior explicit record facets and
returns a new Copy value with ambiguity set. The proof cannot be constructed
publicly; it comes from reviewed SingleEntry metadata and actual duplicate
keys. AdmittedNameCandidates::record_evidence_with_scalar_duplicates creates a
fresh cardinality-gated scan and applies its first proved duplicate (one is
sufficient). No duplicate returns prior UNCHANGED, never infers NonAmbiguous or
Complete. Unreviewed/ordered metadata refuses even when no candidates exist.
All original findings/errors/groups remain accessible by independent traversals.

The host MUST bind definition metadata, collection and prior facets to the SAME
record/document/revision. This adapter does not authenticate IDs or completeness,
merge records, replace provenance, infer no leading loss or discover all scalar
definitions. It supplies neither final governing state nor adoption/old-record
fallback. A known field duplicate does not authorize semantic use; strict presence
now blocks, and a per-query labelled INT-031 ambiguity exception still cannot
bypass incomplete/unavailable/cut text. Missing duplicate findings do not prove
absence/uniqueness or permit stamping.

No allocations, copies of source/captures, ledger changes, default insertion or
source mutation. Retained context/findings/backing remain host aggregate retention.
The existing quadratic diagnostic scan cost remains; a first-witness helper is
not a complete inventory or throughput promise. No owner-review file/hash or
inactive registry gate changes. L3-REG-015's full matrix/digest/provenance fixtures
and field/record classifier acceptance remain unmarked; these are prerequisites.

Tests specified before code: all 18 prior facet combinations with a real equal
G\PN duplicate; both direct witness and fresh-scan helper; no-finding retention
for empty/singleton/error-only inputs and both cardinality refusals; strict/opt-in
presence AND absence in the same record, cut/incomplete/unknown still blocking;
multiple findings/errors retained, idempotence, source/replay and ledger untouched.
Citations: 106-24R1 Table 9-2 PROGRAM NAME p.9-10, COMMENTS p.9-13; Ch9 §9.4.2
p.9-2; Ch6 §6.2.3.11 f and INT-021/048 for duplicate SHA's independent safety rule.

Five executable fixtures cover the 18-state truth table, four no-finding source
shapes × 18 prior states, strict/labelled actual presence and absence, equal and
different opaque SHA duplicates (no verification claim), and independent errors/
group traversals/source accounting. Twelve meaningful compiled mutants are killed:
missing/conditional ambiguity, lost cut/promoted completeness, helper bypass,
no-finding inferred classifications, cardinality bypass, requiring another group,
SHA-only handling and equal-value rescue. Full matrix acceptance is not claimed.

Final local checks: all 405 workspace tests pass; formatting, Clippy and rustdoc
with warnings denied, trace and diff checks pass. L3 marker coverage stays
27/487; no whole-matrix or reader-wide completion is claimed. No owner comparison
artifacts, dependencies or workflow/job names changed.
