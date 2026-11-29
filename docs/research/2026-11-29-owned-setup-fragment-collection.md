# Atomic owned setup-fragment collection

Authority: ADR-0036 setup copy A and the owner 2026-11-28 budget decisions
under L2-ROB-003/L3-ROB-004. The source boundary remains the reviewed
Format1Data prefix/text split (106-24R1 Chapter 11 section 11.2.7.2,
Figure 11-34, p. 11-50). This is the retention mechanism portion of setup
copy plan step 2, not the joining/provenance portion of that step.

`OwnedSetupFragments` admits inline control state, then explicitly appends
owned fragments in caller order. Each append makes exactly the existing
single-fragment text copy from current-packet spans, keeping raw CSDW bytes.
No source lifetime, core owner or packet-facts object can enter the collection.
Existing owned text buffers move without copying; text_spans borrows the
ordered pieces (including empty pieces), not a second combined text store.

## Charge and transaction

Actual retained charge is collection inline size + vector capacity times
OwnedSetupFragment size + every fragment's text capacity. Embedded fragment
headers are covered by vector slots, never added again. Caller-owned current
packet storage is separate; allocator-private overhead remains uncertainty,
not RSS. Stack temporaries are not heap-retention claims.

Before any allocation, append reserves the new text length plus any planned
replacement-slot capacity. Growth builds a private exact slot vector; old
and new vector backings are both charged at peak overlap. Actual text/slot
capacities are reconciled against that peak before subtracting the retired
old backing from the final charge. In particular, a final state fitting the
limit cannot excuse a construction peak above it. With spare capacity, only
new text is allocated/charged. No fallible operation follows publication.

Failure drops only private construction and rolls the ledger back. Prior
bytes, text pointers, vector capacity, fragment count and logical length stay
unchanged. No refused packet is buffered or run terminated. Explicit retry
requires a still-available/reacquired source after relief. Drop does not refund;
release managed_bytes only after actual collection release, using the SAME
aggregate ledger. A shared-thread caller holds one external lock throughout.
The collection does not verify callers' ledger bookkeeping/identity.

Exact vector growth is intentionally simple and may move O(n) headers per
append (O(n squared) over a growing sequence); it never moves payload bytes.
No throughput/whole-parser memory bound is claimed. Future growth optimization
must retain the same peak accounting and atomicity. There is no new size cap.

## Independent oracles and remaining integration

Literal three-fragment input strips each prefix once and retains split text,
controls/high bytes and an empty third text. Caller mutation/drop leaves owned
bytes unchanged. Pointer checks prove existing text is not recopied. Exact
Debug contains counts only. Charge assertions use independent inline/slot/text
capacity sums, including exact-fit empty admission and shared-ledger relief.

Private builders inject allocation failure, malformed construction and excess
slot capacity. The excess-capacity test's final state fits while its overlap
peak does not; it must refuse and preserve prior state, then explicitly retry.
A spare-capacity append fits at exactly the additional text charge. Integer-only
length/planning overflow cases run natively and in the unchanged required i686
job. No large allocation or new dependency is needed.

INT-011/045/048 joining, channels, original source mappings, immutable packet
facts/integrity evidence, snapshot/error retention and actual core progress
remain separate work. A caller must not interpret explicit collection append
as approval to join or as Complete/governing/usable text. No L3 acceptance
marker is added: trace remains 26/487. Registry rows remain inactive and the
single all-tables comparison document is not built by this slice.
