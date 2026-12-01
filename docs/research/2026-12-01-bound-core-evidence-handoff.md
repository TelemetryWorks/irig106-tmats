# Source-bound E1 handoff and strict core header association

Coordinator authorizes the next slice after #232 merge f38d3579. This first
private factoring of the [concrete receipt contract](2026-12-01-core-receipt-transaction-contract.md)
keeps E1's source reference through enclosing validation. It does not yet
parameterize the engine, couple core receipt slots or implement E3. Those follow
this source-binding prerequisite; the pending host policy does not block it.

Tests/design first. Add a private BoundCoreEvidence containing the validated
OwnedCoreEvidence and actual borrowed PacketInfo reference. No Clone/Default/
from_parts/public constructor. capture_bound requires the actual CorePacketSource
and a live enclosing reservation, reusing E1's complete clone/source validation.
The existing capture path delegates through this bound result; it remains an
unadmitted kernel beneath the caller's full reservation/commit.

A source-only validate_header_observation function compares channel/data_type/
sequence with Some(raw header value), and packet_offset with Some(info.offset).
None and wrong values refuse, never repair. Other supplied origin keys and
format/version/scope facts are unchanged; this is a request association check,
not field validity or a binding producer. It is usable before preview/routing,
without allocation/capture/debit even for unretained events. A same-channel
unavailable barrier with a Packet payload can therefore come only from unknown
scope/FRMT/RCCVER, never a missing header sequence supplied as None.

BoundCoreEvidence.validate_receiver repeats actual source pointer identity,
all E1 field comparisons and strict header observation agreement before commit.
A foreign equal-content capture cannot pass because its values happen to match.
The final into_owned move is infallible and drops the source borrow; the actual
receipt handoff uses it after the full transaction commit. The existing E1
capture remains a compatibility kernel returning an unadmitted value earlier;
it makes no enclosing-receiver or receipt claim and publishes nothing. The token proves
an enclosing reservation exists, not its sizing or a record's authority.

Tests pin each None/wrong option independently at zero and nonzero offsets,
raw unknown header codes, unchanged host optional keys/profile facts, equal-
content foreign receiver, corrupted bound metadata and post-build revalidation.
A charged enclosing test owner orders preflight, reserve, capture, revalidate,
commit and move; prior owner/ledger/source stay exact on every refusal, and
successful owned evidence survives source clear/drop. Existing E1 corruption
and all legacy source/candidate tests remain. No unsafe-policy change or new
requirement marker.

This is header/source handoff only. raw_csdw/text_span, DATA pointers/pieces,
complete temporary peaks and the actual core-receipt engine remain independent
checks. No public API, source-less producer, host summary/discard/archive,
record/revision eligibility or usable N is introduced. The HARD first-public
B1c/E3 committed untimed allocation-counter gate in tests/ is unchanged, without
library policy weakening, a hidden hook or new dependency. Registry/checkpoint
artifacts and dependency pins stay fixed.


## Validation

Tests/design first at `89eff168`; draft #233 opened before implementation
follow-ups. MSRV 1.85 full workspace/all features: **692 passed**, including
149 library tests. Stable Clippy (all targets/features) and rustdoc with warnings
denied, formatting, trace freshness, whitespace and 370 relative Markdown file
links pass. No local i686 run or allocation-counter claim.

All **24 compiled mutants were killed**: accepting None, omitting each strict
comparison, accepting zero as a wildcard or converting None to zero, resetting
offsets, losing receiver identity/metadata/header recheck, partial secondary
comparison, old capture identity, or corruption during the final move. Each run
used the full library plus core_source/paired_spans/setup_stream integration
targets, without positional name filters. Mutated source was restored.

The real zero-valued header fixture pins Some(0) as present while None remains
mismatched; nonzero headers/offsets reject a supplied zero wildcard. Public
exports, manifests/lock, workflows, unsafe policy and registry/checkpoint
artifacts remain unchanged. Actual core-receipt slots/transaction, DATA geometry
and concrete producer paths are still next; this header/source prerequisite
adds no public API or host policy and does not close their remaining gates.


Coordinator/reviewer record: #233 APPROVE at `2a141017`, merged `a9cd4e12`.
Exact-head CI 46574018227 passed 12/12 and CodeQL 46574013036 passed 3/3;
the independent reviewer killed all 16 reported mutants. The next private
[generic transaction](2026-12-01-generic-core-receipt-transaction.md) retains
these strict Some(header)/Some(offset) and source-identity checks.
