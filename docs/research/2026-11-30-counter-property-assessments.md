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
WP versus unrelated WI, wrong arity and high-byte per-property constraints; all
physical/no-name/EOF regions and fused replay; marker/query refusal before empty
success; changed per-property role maps and descriptor permutations; assessment
lifetime independence; 1 MiB payload Debug bounds. Private production reader seam
injects one typed selector refusal while later properties and physical rows
still appear. #201 F10 is pinned by [WP,wp,Wp] -> FamilyOverlap(0,1).

No L3 marker, active row, usable N, property-union membership, counter readiness/
coverage/pass, new dependency/workflow or owner checkpoint/hash change. Counter
rewriting remains out of scope under ALL owner-approved INT-066 A conditions.
