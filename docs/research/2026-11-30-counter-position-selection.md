# Counter slice 1: explicit positional source evidence

Authority: the reviewed #194 [source-bound counter plan](2026-11-30-source-bound-counter-plan.md),
INT-035/036/037 framing/projection, INT-038 canonical identities, INT-040 positional
scope uncertainty and the approved #86 analysis. 106-24R1 Ch9 §9.4.2 p.9-2,
§9.5.1 a pp.9-5–6 and Table 9-7 p.9-117 provide the existing name/context and
WP/MNF fixtures. No registry row or semantic rule is activated.

CounterIndexSelection borrows one explicit NamePattern plus an ordered parent
position slice and a governed position. Constructor validation checks only that
all positions are declared, in parent order then governed, without summing or
iterating to pattern arity. It does not authenticate semantic roles/review/basis.
Repeated/overlapping declared selections are retained literally, not deduplicated
or inferred to be a standard counter mapping; the host must supply its reviewed
role mapping. No extra semantic role restriction is invented in this slice.

RawItem::select_counter_indices checks the document marker, then requested parent
arity before ANY no-name/data result, then freshly proves the current item's
exact ASCII literal/slot shape. Other shapes return the original Unaligned probe,
including NoFramedName, LiteralMismatch, WrongShape and NeedsDamageAnalysis. No
prefix/wildcard/EOF alignment is promoted to a complete tuple. Future proved
prefix exclusions/readiness classification remain separate from this selector.

Only ExactShape supplies CounterIndexEvidence. Retain original raw/name spans,
source/raw slices, the original governed AsciiIndexSlot and the selected parent
positions. Scan each selected source slot without allocating a tuple; compare
readable parent tokens canonically, retaining the first contradiction in caller
parent order while still counting ALL unreadable parents. Unknown parents impose
no restriction; parent_compatibility is not a scope-binding/readiness verdict.
Expose each parent slot in declared order via fresh fused source rescans, keeping
its raw span/bytes and explicit Unusable value. Unusable governed evidence stays
in its own slot. Missing declared slots after proof are typed defensive errors,
not empty or shifted evidence. Query tokens give identity only, not imported
source/record evidence. No requested query/source pattern borrow is retained;
source and parent-position storage must outlive their borrowed evidence.

The signed D-1\WP-1-1-x-2 case keeps parent m unknown and governed e=2. Both m=1
and m=2 remain compatible with one unreadable parent; occurrence x=2 contradicts.
Zero/excess parents stay readable facts, with no ancestor/range checks and no
fixed-width conversion. Values never influence selection. Pattern literals are
whole-sequence/case-insensitive through the already reviewed probe, and literal
digits never become index slots. Scope/member sets, physical ordinals, document
scanning, managed collections, report/coverage/record qualification stay later.

Counter rewriting is out of scope; any future recompute follows owner-approved
INT-066 A exactly (complete members, contiguous 1..k, no unassigned evidence,
k within the counter's range, original kept on refusal). The full signed
[INT-066](../INTERPRETATIONS.md#int-066) conditions govern: an existing unique
well-framed reviewed target, established applicability/parent scope, no compatible
unassigned evidence, no renumbering/insertion or opaque X/private count guessing.
Unknown evidence, duplicate target, gaps or out-of-range result refuse the rewrite.
The explicit malformed-old-VALUE allowance does not validate that old counter.
This selector implements no rewrite, effective counter, pass or semantic absence.

No allocation or ledger mutation; control state and the governed token are inline,
all source bytes borrowed. Parent traversal/comparison is O(actual parent entries
× supplied name bytes); no work/storage is sized by index magnitude or declared
arity. Caller-retained metadata/control/source and collected slots still require
aggregate accounting. No whole-reader/RSS bound. All registry rows inactive and
owner comparison document/rows/checkpoint hashes unchanged. No L3 marker claimed.

Tests before code: signed unknown-parent tuple and known contradictions; empty,
control-only, zero/huge/governed slots in place; explicit non-last/reordered and
repeated syntactic selections; metadata position/query arity refusal on no-name
and mismatching data, marker precedence, actual field/value/EOF distinctions,
wrong path versus bad slots, hostile metadata arity, fresh proof across documents,
source pointers/nonzero spans/notices/replay/ledger, borrowed lifetimes and bounded
Debug. All expected positions/classes are independent literal oracles.

## Local verification

Eight focused tests pass, including 256 independent parent-unknown/query masks,
exact signed source coordinates, wrong request/marker precedence, non-last and
repeated selections, >u64 parent disagreement and a 1 MiB opaque value. All 469
workspace tests pass; formatting, Clippy/rustdoc with warnings denied, trace
drift and diff checks pass. Coverage remains 28/487 with no L3 acceptance.

Twenty-two compiled mutation probes are killed: first-only/omitted metadata
validation, inclusive arity/wrong part/occurrence declaration, missing/wrong-scope
marker guard, too-many/too-few query acceptance, omitted fresh shape gate, assumed
last governed slot, value-inclusive governed span, raw/u64 parent equality, last
contradiction/wrong parent ordinal, missing/truncated unknown count, reversed
parent view, payload Debug, and copied raw evidence. Source restored afterward.
These are selector tests, not whole-reader intensive completion, semantic counter
coverage, a retained-collection admission or an allocator/RSS bound. No dependency,
CI job-name, registry activation or owner review-document/hash change occurs.
