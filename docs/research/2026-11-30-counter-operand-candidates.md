# Fresh scoped counter-operand name observations (second #210 slice)

Authority: reviewed #210 at 87cc3682 and [#211 metadata descriptor](2026-11-30-counter-operand-binding.md)
at c2d3c0bf, merged. This implements the lazy source-selection stage only.
MNF/WP/WI fixtures cite 106-24R1 Table 9-7 p.9-117; index context §9.4.2 p.9-2 /
§9.5.1 a pp.9-5–6 and signed INT-035/036/038/039/040. G\106/TK1 are API-shape
oracles (Tables 9-2 p.9-10 / 9-4 p.9-48), not certified counter roles.

## Tests and design before code

The scoped-owner method guards its actual document marker, then binding logical
arity against its actual retained query length, before producing an iterator.
Every original physical header is yielded in source order with exact ordinal,
document/query/descriptor references and a read Result. No caller supplies another
source/query, cache, field key or public reader. No error/unrelated/EOF/duplicate
entry is filtered. All values remain uninterpreted original bytes.

Use RawItem::aligned_ascii_indices freshly for each target pattern. Non-exact
shapes retain the entire fresh probe, with WrongShape, LiteralMismatch, damage and
NoFramedName distinct. Only ExactShape supplies source slots. Walk actual slots,
look up each exact position in the complete explicit mapping and compare with
the mapped query token by canonical IndexToken equality. No machine conversion,
value parsing, zip compaction, default occurrence or governed-token substitution.

An aligned read has private scalar evidence: Exact only when every slot is
readable/equal; UnresolvedIndices when unknowns remain without contradiction;
otherwise the first contradictory MAPPING ordinal (not necessarily first in
source order), with its actual slot position/span. Continue through every slot
to retain the full unreadable count, even after a contradiction. Missing/extra/
unmapped/error slots refuse that item, never fabricate an exact name. Original
slots remain accessible through a fresh syntactic slots() view; it is not another
semantic binding result. Read evidence cannot be supplied to a public factory.

These are name observations only, never field states, Missing/default, semantic
cannot-evaluate, presence/absence, usable N or pass. Unaligned results are not
all-scopes blockers; later composition must apply proved prefix exclusions and
candidate-completeness/record/rule/basis gates. EOF presence diagnostics remain
raw and available, never a fabricated counter field. Managed candidate retention
and per-candidate raw decimal reads remain the next separate stages.

Six integration tests and three private units were written first; baseline
compilation fails missing new symbols. They pin all-physical/adjacent-repeat/
value/error retention, exact original pointers/spans/metadata, known contradictions
over unknowns in reordered mappings, no slot shift, actual query guards on empty/
no-name data, reused/unused/zero-slot mappings, canonical controls/zero/above-u64,
10,000-digit source index plus 1 MiB opaque value, bounded exact Debug and fused
replay/slot access without ledger/capacity changes. Caller-collected test vectors
are not a managed-retention API or a claim that output control is free.

Private tests inject one per-item error and prove later items survive; truncate/
extend/substitute the aligned slot iterator and retain projection errors. Guard
wiring tests fabricate a marked-document scoped owner through a cfg(test)-only
crate-private helper. Real public scoped admission refuses marked sources, so
that owner cannot exist in production. This is defense-in-depth wiring evidence,
not an alternate constructor or source-proof path in release. The private reader
substitution is available only to this module's tests; production always reads
fresh immutable items. No extra source/reference arrays, captures, index, sort,
allocation or ledger mutation; retained controls/backing stay in the aggregate
domain. Work follows actual source and mapping bytes; lookup is linear per slot
in supplied mappings, with no throughput claim or magnitude-sized work.

All registry rows remain inactive and comparison/checkpoint hashes fixed. No new
L3 marker, definition/basis/record/default/effective-field proof or interpretation.
All INT-031/034/048 and INT-066 A conditions remain unchanged.

## Validation

MSRV 1.85 full workspace/all-features: 579 tests passed, including four scoped
owner lifetime doctests. Stable Clippy all targets/features with warnings denied,
rustdoc with warnings denied, fmt, trace freshness, diff whitespace and relative
Markdown file targets passed. Coverage remains 28/487; only existing INT rows
acquire tests. Required CI/i686/CodeQL job names, dependencies and registry source/
comparison/checkpoint files are unchanged. Native validation does not claim a
local i686 run; the unchanged CI job runs all library units on that target.

Seventeen compiled mutations were run with separate target selection and no
integration-name filter: lib plus operand candidates, binding and scoped-union
integration targets, with --no-fail-fast. All were killed: arity/marker guards
removed; raw equality; query zero instead of explicit index; last rather than
first mapping contradiction; unknown accepted; missing slot-count guard;
unreadable count erased; wrong span/ordinal; first item skipped; first item only;
payload Debug; unknown hides contradiction; unmapped slot accepted; position
shift; contradiction ignored. Source restored after every run. The marker kill
uses the explicitly artificial cfg(test) owner, and defensive error retention
uses the private injected reader; neither is a release construction path.
