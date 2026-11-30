# Counter slice 4b: one physical row, all property assessments

Authority: independently approved #200 request/provenance contract, merged
#201 descriptor, #196/#197 fresh selector/prefix behavior, signed INT-035–040 and
#86. 106-24R1 Ch9 §9.4.2 p.9-2 / §9.5.1 a pp.9-5–6 give framing/index context;
Table 9-7 p.9-117 gives MNF\N, WP and WI. These remain reviewed fixture shapes,
not a complete/active MNF property rule. No new interpretation.

TmatsDocument::counter_property_items checks the document marker FIRST, then
query arity against the validated set's explicit logical parent arity, BEFORE
creating even an empty iterator. The descriptor has already checked all
properties; no first-property authority or source-dependent request validation.
The outer fused iterator yields EVERY original physical RawItem/ordinal exactly
once, including repeats, no-name/layout/unrelated/EOF regions. Each row owns one
RawItem header and borrows source, set/property metadata and query controls.
No source bytes are copied, decoded, selected or coalesced.

row.assessments() is a fresh fused lazy traversal over EVERY property in input
order. Each property result carries physical ordinal, property ordinal and exact
original raw span, plus the original Result<CounterIndexRead, error> and existing
prefix Result. Use that property's own selection/roles and the shared explicit
query; never reuse the first descriptor's mapping. Errors remain entries and
neither stop nor filter either iterator. A source exclusion for one property
never erases another property's unknown-parent/unassigned/unfinished evidence.
No truth/readiness/absence reducer or witness grouping is added in this slice.

Reuse #197's prefix gating through a crate-private helper, behavior unchanged:
only framed WrongShape/NeedsDamageAnalysis gets negative prefix evidence.
Aligned source facts stay separate, LiteralMismatch and NoFramedName get None,
and prefix None never masks a selector error or implies unrelatedness/absence.
EOF/presence wildcard completion never becomes a counter property or positive.
Multiple diagnostic relations to one physical row are assessments, never
fabricated physical occurrences; property ordinals are local slice positions,
not registry/review/record IDs. At most one clean ExactShape property follows
from the #201 family proof, but unfinished damage may have several assessments.

No allocation, ledger mutation or source/candidate collection. Cursor/row/query/
source/property metadata and caller-collected assessments still require aggregate
memory-A retention accounting; 4c must pre-admit all physical/association/index
capacities. Returned assessment values retain only source/parent-role borrows,
not the row/query/pattern/set controls. The row itself needs its metadata/query
alive for lazy replay; a row may outlive the outer cursor. Debug prints scalar
metadata only. Borrowing is not proof of same-record authority or a usable rule.

Tests first: literal #200 seven-item WP/WI oracle with all 14 tagged assessments,
original source spans/pointers/values, adjacent repeats, zero-prefixed e; unknown
WP versus unrelated WI, wrong arity and high-byte per-property constraints (including one proved
exclusion alongside another unproved mapping in the same row); all
physical/no-name/EOF regions and fused replay; marker/query refusal before empty
success; changed per-property role maps and descriptor permutations; assessment
lifetime independence; 1 MiB payload Debug bounds. Private production reader seam
injects one typed selector refusal while later properties and physical rows
still appear. #201 F10 is pinned by [WP,wp,Wp] -> FamilyOverlap(0,1).

No L3 marker, active row, usable N, property-union membership, counter readiness/
coverage/pass, new dependency/workflow or owner checkpoint/hash change. Counter
rewriting remains out of scope under ALL owner-approved INT-066 A conditions.

## Verification

Initial oracles and the requested three-alias fixture were committed before
implementation. Rust 1.85.0 passes all 513 workspace tests: six new source
integration tests, one injected-error unit test and the #201 follow-up fixture.
Clippy/rustdoc with warnings denied, fmt, trace freshness and diff checks pass.
Coverage stays 28/487, with no new L3 marker. Source property union/admission
and semantic evaluation remain future work, not acceptance from this scan.

Reproduced the reviewer's #201 F10: reversing the inner pair loop still passes
the old eight descriptor tests, then is KILLED by [WP,wp,Wp] -> (0,1).
Seventeen additional compiled local mutations on 1.85.0 are killed: omit
marker/query guards; shift physical/property ordinal; only first property;
stop on no-name; use first property's mapping for all reads; use wrong query;
discard prefix results; use name span instead of raw span; skip physical rows;
Debug prints raw payload; silently retry an injected selector refusal; reverse
property order; filter errors; filter non-Aligned results; use first property's
mapping for every prefix. The last probe needs a damaged-row role oracle where
one property excludes and the other remains unproved, checked in both orders.
All probes were restored before final tests. This is local mutation evidence,
not independent review or an allocator trace. Existing #197 prefix behavior is
shared unchanged, not reinterpreted. The reader seam is module-private and
production always uses fresh #196 selection; only unit tests inject a refusal.

All registry rows and owner comparison/checkpoint artifacts/hashes, dependencies,
required CI/CodeQL job names and existing metadata-validation code are unchanged.
No new owner interpretation or INT-066 rewrite permission is recorded.
