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
The final into_owned move is infallible and drops the source borrow; the enclosing
caller must invoke it only after the full transaction commit. The token proves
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
