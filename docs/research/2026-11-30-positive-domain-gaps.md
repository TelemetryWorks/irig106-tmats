# Compact positive-domain gap coverage (mathematical view)

Authority: INT-038 canonical identity, INT-040 independent domain/cardinality/gap
checks, INT-055 raw numeric-field grammar, #187–191 reviewed primitives, and
L3-VAL-003's explicit inclusive compact bounds. Indexed-entry context: 106-24R1
Ch9 §9.5.1 a pp.9-5–6; approved [index/counter analysis](2026-11-28-index-duplicate-counter-development-analysis.md)
(#86 3a1b590). No new interpretation, vocabulary or semantic authorization.

Add positive_domain_gaps(upper: &RawDecimalToken), returning Result<fresh fused
iterator, IndexDomainRequestError>. Reuse #191's DecimalInteger request guard
before any result, including empty inventories/N=0. Reuse positive_domain_groups
to identify Within groups only. Zero/Above groups never fill positive-domain
positions, and remain fully retained through the inventory/domain APIs.

Zip two independent Within-group cursors with virtual leading/trailing domain
boundaries. For each adjacent pair, the lower endpoint is previous+1 or literal
1; the upper endpoint is following-1 or canonical N. Keep only lower <= upper,
comparing canonical digit length then lexical digits. A positive following
identity always has a predecessor. This yields maximal nonempty inclusive
missing intervals throughout 1..N, including one [1,N] when no Within identity
exists, and no interval for N=0. No loop/storage is sized by N or a missing run.

PositiveIndexGap borrows both complete adjacent Within witness groups, when
present, and virtual endpoint descriptions. Missing neighbor groups are explicit
None at domain edges; zero/excess witnesses are not fabricated into neighbors.
Endpoint digits borrow fixed bytes or reviewed #188 successor/predecessor views.
The cursor and returned intervals borrow the upper's digits; the host must retain
its original count token/warnings/basis separately for a qualified report. The
existing domain-group cursor's self borrow is relaxed to its stored slice lifetime
(with the upper borrow unchanged), allowing composition and returned views to
outlive a temporary inventory wrapper; no classification/guard logic changes. No
repaired key, observed member or allocated numeric string is created.

This completes only mathematical leading/interior/trailing coverage relative to
a supplied inventory and bound. It is NOT semantic absence, a missing-field
finding, counter pass, complete membership proof, valid N or a usable counter.
Record/rule/parent binding, applicability, scalar/effective-field eligibility and
all compatible unassigned/damaged membership evidence remain mandatory before
counter validation. N=0 is the mathematical empty domain, never permission for a
zero counter. Empty gap output with Zero/Above evidence still does not pass; the
independent domain/cardinality observations remain required. L3-VAL-001/002/003
stay unmarked until rule-bound contracts are complete. All registry rows inactive.

No allocation, source sorting/copy, ledger mutation, integer conversion or
magnitude expansion. Work follows supplied witness/token bytes and compact
endpoint traversals; each independent cursor visits the same immutable input.
All result/control storage is fixed inline borrowing. Caller-collected results/
digits and backing still need aggregate memory-A accounting; no whole-reader or
RSS bound. Owner comparison files/hashes, dependencies and CI names unchanged.

Tests before code: literal leading/interior/trailing/all-missing/zero cases;
canonical aliases/controls at either neighbor with all pointers retained; every
bounded inventory subset and N against independent integer set difference/run
compression; huge excess indices clipped to N without wrap; maximum ten-digit
raw N as one interval; wrong-tag refusal independent of data/N; fused independent
traversals, interval lifetime, source offsets/notices/ledger and bounded Debug.

## Local verification

Eight focused fixtures pass, including all 5,120 bounded inventory/domain cases
against an independent integer missing-run oracle. All 452 workspace tests pass;
formatting, Clippy/rustdoc with warnings denied, trace drift and diff checks pass.
Coverage remains 28/487 with no new L3 acceptance. Owner comparison artifacts/
hashes, dependencies and required CI job names are unchanged.

Sixteen compiled mutations are killed: omit either virtual domain boundary,
allow Zero/Above to fill positive positions, make either endpoint exclusive,
start at zero, use raw upper spelling, reject singleton intervals, compare empty
intervals lexically or by length alone, use the wrong trailing upper, swap the
preceding witness group, truncate the following group, print payload in Debug,
or stop after the first gap. Source restored afterward. This is mathematical
mechanism evidence, not qualified counter/whole-reader intensive completion or
an allocator/RSS bound.
