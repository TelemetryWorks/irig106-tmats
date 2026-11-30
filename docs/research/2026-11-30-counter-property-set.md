# Counter slice 4a: borrowed, family-disjoint property descriptor

Authority: #200's independently approved [request/provenance contract](2026-11-30-counter-property-union-contract.md)
at 944ade94, the #194 plan, existing #196 selections and signed INT-038/039/040.
106-24R1 Ch9 §9.4.2 p.9-2 / §9.5.1 a pp.9-5–6 supply case/index context;
Table 9-7 p.9-117 supplies WP/WI and MNF\N syntax. Literal TK1 is Table 9-4
TRACK NUMBER/CHANNEL ID p.9-48; CO and CO-n are separate Table 9-11 rows
p.9-166. Synthetic path vectors below test API equality/boundaries ONLY, not
additional reviewed standard attributes or active rules.

CounterPropertySet borrows the original ordered slice of CounterIndexSelection
values. Group and logical parent arity are explicit arguments. Construction:
empty -> EmptyProperties; then per-property group followed by parent-count
checks in original slice order; then all family pairs in lexicographic ordinal
order. Each failure is a typed REQUEST error with exact supplied ordinals and
expected/actual group or arity. No source document, query or ledger participates;
constructors therefore have no document-marker precedence to invent.

Selections already prove syntactic position existence; the new descriptor never
infers/validates their semantic roles or authenticates review, source hashes,
record/basis, completeness of a member-property declaration or a usable counter.
Equal parent arity is not proof of a shared logical meaning. Preserve original
parent order/repeats and governed positions. No metadata sorting, deduplication,
copy, scalar/field classification, registry activation or source union occurs.

All properties must have the explicit group. With that prerequisite established,
family equality compares the ordered WHOLE literal parts, ASCII-insensitively,
requiring equal path lengths. Occurrence presence, index arities and role mappings
never distinguish families in this initial supported API. Duplicate/case-only/
overloaded families refuse with FamilyOverlap, retaining both input ordinals;
this is unsupported metadata, NOT Invalid TMATS or a new recovery interpretation.
The cost and the legitimate CO/CO-n illustration remain exactly #200's contract.
A clean ExactShape cannot match two accepted families (#173's exact-path rule).

No allocation or ledger mutation: fixed borrowed control, loops over actual
property/part/literal slices, no numeric-arity-driven loop/storage. Source and
retained metadata/control still need aggregate memory-A accounting later. Public
accessors expose the explicit group/arity and unchanged borrowed selection slice;
Debug prints scalar metadata only. No query validation, source assessments,
retained union/index, physical membership, readiness/coverage or pass is supplied
until later slices. Owner comparison artifacts/rows stay unchanged and inactive.

Tests before code: original WP/WI pointers/roles/control; every group pair;
empty and hostile arity requests; per-property/error-pair order; aliases in
separate buffers; differing occurrence/arity/roles; literal digits/prefixes/
part boundaries; independent family class matrix; last-pair detection;
large borrowed literal and bounded Debug. Counter rewriting remains outside
this work under every owner-approved INT-066 A condition. No L3 marker claimed.

## Verification

Initial fixtures were committed before implementation. All 505 workspace tests
pass on Rust 1.85.0, including eight new descriptor tests. The independent
family-class matrix has 64 cases, and the explicit-group product has 169 cases.
Clippy/rustdoc with warnings denied, fmt, trace freshness and diff checks pass.
No requirement acceptance marker is added; coverage remains 28/487.

Twenty-two compiled local mutations on 1.85.0 are killed: accept empty; skip
group/arity; check only first property/first pair or skip the last pair;
case-sensitive, prefix, first-part-only, ignored-first-part or missing path-length
comparison; let occurrence/slot arity/governed role distinguish families; swap
pair fields/shift property ordinal; reverse pair precedence; take arity from the
first property; drop first accessor entry; Debug lists properties; overlap before
basic checks; flatten part boundaries. Probes were restored before final checks.
These are local test probes, not independent review or an allocator trace.

No existing source-selection/admission behavior changes. Owner comparison/
checkpoint files and hashes, registry activation, dependencies and required
workflow/CodeQL names are unchanged. The #200 contract review is recorded as
APPROVED, not retroactively attributed as a new owner interpretation.
