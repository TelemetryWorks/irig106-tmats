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
fresh validation happens before readiness; receiving-source identity is checked
again at commit. R3b F1 removes the redundant full re-scan there because the
source borrow and private ready table remain immutable. No public builder, source substitution or output-size flag.
The source stays external, charged exactly once and unchanged by metadata
replacement. The prepared table grants no record/closure certificate.

The preparation uses an existing live reservation token, not a second ledger
or nested reservation. check_peak accounts retained additions plus any actual
external temporary capacity while it is live. A private commit_into checks
receiving-source identity, performs ONE commit_replacing(retained additions, retired metadata),
then the infallible output move. The production standalone path has no temps
or retired backing (both 0). The staged test retires a REAL previously admitted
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


The test-only Enclosing uses opaque extra scalar controls solely to make its
inline larger; they are not a phase-role inventory. PreparedFrames fixes the
Output type through PhantomData, keeps its actual source borrow, and has no
public mutable state. The production path reserves, prepares, checks and commits
within one operation. A reservation borrow proves ordering, not a standalone
record/budget certificate; no prepared table can be publicly adopted.

## Implementation validation

Five new enclosing-frame tests and one ledger-primitive test pass, including
the mandatory exact success charge with REAL prior admitted metadata. Temporary
spare capacity and region spare capacity each independently refuse while the
old owner is still charged, then explicit relief/retry succeeds without residue.
Preparation remains valid after the test-only temporary owners drop; the final
receiving-source check precedes commit and finish. No production prospective
append, immutable record identity or phase hand-off is claimed. Framing an
extent does not supply R2a source-EOF or a time-seal proof.

Sixteen compiled mutants were killed in separate full-library runs (220 tests,
no name filter): standalone versus enclosing charge at preflight/commit;
double/omitted header or slots; premature finish; ignored temporary peak;
length versus actual spare capacity; skipped retirement; retaining reservation
peak rather than retained additions; missing commit-source validation/count/
capacity/excess guards; ignored source identity/full framing syntax. Source
was restored before final checks. No integration mutation coverage is claimed.

MSRV 1.85 workspace/all-features: 774 tests pass, including 220 library tests,
five admitted-setup-frames integration tests and 16 doctests. Stable warning-
denied Clippy/rustdoc, formatting, trace freshness, 453 relative links/11 anchors
and git diff --check pass. No local i686 or allocation-counter run is claimed.
The public source/framing/sequence/candidate suites remain unfiltered. No
public export, manifest/lock, dependency, app, workflow, registry or library
unsafe-policy change; no host-Q9 or final phase-witness claim.


## Independent review and R3b F1

#253 was independently APPROVED at `a3998ab8558cebd945f1ce3fc39c48d1a3b8309b`,
merged `afa2ed8947866e29750e4b07e66e14cc9c28bb95`. All 16 checks passed at the
reviewed head. The reviewer killed the actual stateful transient-peak-commit
mutant with the mandatory ledger tests; the dropped prepare-validation mutant
was redundant while full validation also ran at commit.

The [R3b prospective-append contract](2026-12-01-prospective-frame-append-contract.md)
also carries F1: keep the full immutable-source scan in prepare and only check
receiver identity at commit. The new inconsistent-syntax plus oversized-capacity
fixture pins prepare-time ordering. Its source/generic-output constraints are
unchanged; this optimization is not a prospective-input immutability proof.
