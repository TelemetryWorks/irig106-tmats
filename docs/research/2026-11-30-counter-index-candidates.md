# Counter slice 2: complete physical-item evidence scan

Authority: reviewed #194 plan, #196 positional selector, approved INT-035–040 and
#86 analysis, and #177 completed-prefix negative constraints. 106-24R1 Ch9
§9.4.2 p.9-2 / §9.5.1 a pp.9-5–6 supply framing/index context; Table 9-7 p.9-117
supplies the existing WP/MNF fixtures. No new interpretation or active metadata.

TmatsDocument::counter_index_candidates takes one Copy syntactic selection and
borrowed parent query identities. Check the whole-document INT-037 marker first,
then parent-query arity, BEFORE constructing any iterator (including empty text).
Reuse the selector's private arity validator. Position declaration remains
constructor-validated; no metadata role is authenticated as a reviewed rule.

CounterIndexCandidates visits EVERY stored physical region via raw_items with
its zero-based ordinal. Return CounterIndexCandidate owning the original RawItem
and its Result<CounterIndexRead, CounterIndexSelectionError>; no filter, dedup,
first match, error stop or no-name omission. Source values do not choose entries.
An ordinal counts empty/layout/raw-only regions too and is local to this document,
not a globally authenticated item/record identity. Each selector proof is fresh.

For Unaligned WrongShape/NeedsDamageAnalysis only, also retain the existing
necessary diagnostic_parent_prefix result using the same pattern/parent query.
A proved ExcludedGroup/ExcludedParent remains available before any future readiness
assessment. NoContradiction is unfinished, never scoped cannot-evaluate, compatible
membership, presence or coverage. Prefix errors remain typed, not dropped or
turned into no evidence. LiteralMismatch is already unrelated to this pattern;
NoFramedName supplies no counter evidence/blocker, and no EOF prefix/wildcard is
imported. Those entries still remain in the scan with prefix None. Aligned entries
retain their first actual parent contradiction and all unknown counts via #196.
No high-byte/wrong-arity name gains slots or a key from a negative prefix proof.

The scan supplies observations/accessors, not a counter membership set, usable N,
full readiness classification, cannot-evaluate/pass, record qualification or
semantic absence. Error or unfinished results cannot be treated as unrelated
by reading prefix None; the selector result must also be inspected. No exhausted
scan or matching numeric evidence proves complete rule membership. Active rule/
record/parent/basis binding, managed collection/index, field/coverage and semantic
qualification stay later. Caller query tokens import identity only, not source
facts from another document. No same-record identity is inferred from equal bytes.

No allocation, payload copy, coalescing, sort or ledger mutation. The cursor owns
fixed controls/selection references; each candidate owns fixed RawItem/evidence
headers borrowing source/role metadata. Cursor borrows the query/pattern as needed;
returned candidates retain no query or pattern reference beyond the parent-position
slice already required by #196. Retained controls, source/query/metadata and any
collected candidates still need aggregate memory-A accounting. No whole-reader
memory/RSS or throughput bound. Private reader seam permits a cheap injected
per-item error to pin retention and continued iteration; it changes no public API.

Counter rewriting is out of scope; any future recompute follows owner-approved
INT-066 A exactly (complete members, contiguous 1..k, no unassigned evidence,
k within the counter's range, original kept on refusal). The full signed target,
applicability/scope/range/no-compatible-unassigned conditions remain in force.
No row activation, owner comparison artifact/hash, dependency or CI-name change;
no L3 marker is claimed for this observation-only slice.

Tests before code: literal all-region ordinals/spans/pointers, exact and malformed
families, equal/nonadjacent/empty/opaque duplicates, values never parsed as names,
wrong-shape and high-byte prefix exclusions without fabricated slots, NoContradiction
preserved as unfinished, no-name/EOF never gaining prefixes/members, marker and
arity refusals on empty/layout/unrelated data, canonical/unknown source parents,
private injected read refusal retained with later entries, independent fused
scans, candidate lifetime/source/ledger/notice retention and metadata-only Debug.

## Verification

The workspace suite passes: 476 tests, including six new integration tests and
one private error-retention test. Rust 1.85.0 also passes all 56 library tests
and the six focused integration tests; local mutations used stable 1.100.1. Clippy and rustdoc pass with warnings denied;
format, trace freshness and diff checks pass. No L3 acceptance marker is added
(28/487), and the owner comparison files and hashes are unchanged.

Ten compiled mutations are killed: remove pre-construction query validation;
shift physical ordinals; stop on a selector error; stop on a no-name region;
drop damaged-name prefix assessments; drop wrong-arity prefix assessments;
apply counter prefixes to all unaligned outcomes including EOF; discard prefix
results; print original payload in Debug; and remove the document marker gate.
The no-name mutation first used a nonexistent accessor and did not compile; the
corrected region accessor compiled and was killed (not counted as two mutations).
Mutations were restored before the workspace/check runs. These are local probes,
not an independent review, allocator proof or future readiness proof.
