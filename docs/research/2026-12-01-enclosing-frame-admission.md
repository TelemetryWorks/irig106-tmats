# R3a: enclosing-output frame admission and retained-ledger accounting

Follows [#252's R3 contract](2026-12-01-immutable-byte-revision-framing-contract.md),
APPROVED at c8c1e84d, merged e8be1a37. This is mechanical private admission
factoring only. The existing public borrowed frame owner remains unchanged;
no immutable record factory, source adoption, phase trust or final witness
inventory is added. Owner Q1/Q2 remain pending.

## Design and mandatory tests before implementation

The identity standalone path delegates to one private generic Output admission
kernel, charging sizeof(Output) plus actual region CAPACITY. A private prepared
frame table retains the actual source borrow and source-bearing build; full
fresh validation happens before readiness and again at the receiving-source
commit boundary. No public builder, source substitution or output-size flag.
The source stays external, charged exactly once and unchanged by metadata
replacement. The prepared table grants no record/closure certificate.

The preparation uses an existing live reservation token, not a second ledger
or nested reservation. check_peak accounts retained additions plus any actual
external temporary capacity while it is live. A private commit_into performs
source validation, ONE commit_replacing(retained additions, retired metadata),
then the infallible output move. The production standalone path has no temps
or retired backing (both0). The staged test retires a REAL previously admitted
frame owner, keeps its slots/source intact on refusal, and drops it only after
successful replacement. Test-only temporary Vecs exercise the protocol; no
production prospective-append/temporary-input construction is claimed here.

Mandatory success-ledger oracle: exact ledger B − R + retained additions,
using independent enclosing/region/temporary capacity inventories, and unequal
to B − R + retained additions + dropped temporaries. The spare temporary peak
must refuse before retirement, preserve the old metadata slot and ledger,
then succeed only on explicit relief/retry. Drop never refunds and source
storage is never retired. Native/i686 arithmetic and enclosing-header shortages
remain load-bearing.

Rename BudgetReservation::commit_replacing's argument from actual_peak to
retained_additions, with explicit documentation that external temporaries go
through check_actual and are omitted from the final commit. Its arithmetic
is unchanged. Existing sequence and mapped-transaction production callers
already use this primitive; this work is not its first production use.

Fold #252 N1–N4: independence is for a given appended fragment sequence;
assembled-byte equality across different fragmentation remains reportable
without transferring identity/eligibility; the one-copy rule cites ADR-0036;
and the exact SUCCESS ledger assertion above is mandatory. A public integration
fixture pins equal assembled text with distinct sources and different maps.
No new equality/record API is introduced by that fixture.
