# Legacy Grow fallible-reserve failure seam

Follow-up to the independent #139 review at d649f59: deletion of legacy
Grow try_reserve(1) survived normal fixtures because real allocator failure
was not induced. The production behavior is already correct; this slice pins
that error path without actual OOM, unsafe code or another dependency.

Private production factoring forwards a growth-request callback through the
same NameMatch::read / NameRead walk. Production always supplies 1, preserving
try_reserve(1) before each Grow index/segment push. Only cfg(test) callers
inject other requests. The factoring exists in release builds; the injected
requests and counters are test-only. No public callback/API/global allocator
or parser policy is added.

For a reviewed D-x\MNF\N-y-n-m fixture (106-24R1 Chapter 9 Table 9-7 p. 9-117),
the Grow path requests one segment, three indices and the second segment:
five reserve calls. Tests inject usize::MAX at each call in turn, causing the
ACTUAL production Vec::try_reserve to return deterministic CapacityOverflow.
This includes calls where existing capacity would suffice for the normal
one-slot request. The hook does not fabricate an error before the reserve.
Deleting the real reserve therefore yields a wrong successful result, not a
passing failure stub. Original Allocation cause, callback stopping point,
source bytes, subsequent matching and replay are checked.

A successful injected-one run checks all five calls against ordinary public
match_name identity. Probe and Exact are run with a panic-on-use callback:
they must not consult this Grow-only hook. Probe still materializes no storage;
Exact retains its source-validated exact reservations and budgeted admission
contract. The existing i686 --lib job runs these private unit fixtures too.

Injected request sizes are integer fault-wiring evidence, not parser coverage
or a simulation/measurement of real memory exhaustion. Production still uses
one-slot requests and real fallible Vec allocation; platform allocator-OOM
behavior is not newly claimed. No grammar, raw data, key identity, notices,
source ownership, budget amount, refund/retry policy or trace marker changes.
Core/Q22, group collection, qualified-record access and registry selection
remain separate; trace stays 25/487.
