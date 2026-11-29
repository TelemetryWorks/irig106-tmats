# Name capture managed-capacity inventory

Before retaining groups for INT-038 collision reporting, their captured-name
metadata needs a measured charge. Memory A and L3-ROB-014/016 require actual
retained capacity, not logical token counts or assumed zero borrowed costs.
This slice inventories one existing NameMatch. It does not implement group
collection, admission/enforcement, a whole-parser bound or core/Q22.

The owned capture tree contains:

- the inline NameMatch, including its Vec header, optional occurrence token,
  group/raw-name metadata and padding;
- actual segments Vec capacity times size_of::<NameSegment>(), including each
  slot's literal projection/index-Vec header;
- actual index Vec capacity times size_of::<IndexToken>() for each live segment.

Do not double-count inline fields or Vec headers as extra heap allocations.
The occurrence token has no separate allocation. If an owning container
already charges slots that embed NameMatch, combine those slots with the two
capture Vec-capacity components, not another standalone inline charge.
Unused segment/index capacity
is charged; no nested allocation exists in an uninitialized spare segment slot.
All size multiplication/addition is checked. Unknown/unrepresentable totals
are None, never zero or a wrapped/clipped charge. Evidence is target-dependent
managed capacity, not allocator-private overhead/RSS.

Name/source spans, projection windows and token bytes borrow the immutable
document. Their backing allocation is excluded from this CAPTURE-ONLY inventory,
not claimed free/released: account that owner once in the wider declared domain.
Pattern metadata, iterator adapters, caller result-collection capacity, grouping,
provenance/snapshots/error retention and ledger synchronization are separate.
The inventory does not automatically charge/refund a ledger or make existing
unbudgeted match/lookup APIs budget-enforced. Admission needs a subsequent
preflight/rollback design covering all retained categories before claiming it.

`storage_inventory` returns scalar quantities without allocating a snapshot
Vec. A separate iterator reports each live segment's index count/capacity/bytes
and source-order position; the totals include every such capacity. Both borrow
or report existing storage without mutation/copying of source/captures.
Inspection does not select a candidate or alter key identity, spelling notices,
collision/duplicate status, field/record qualification or semantic access.

Tests independently compute inline/segment/index byte arithmetic using the
actual target's type sizes and real capacities. Private synthetic-capacity
fixtures pin spare capacity without depending on an allocator's growth policy;
integer-only tests cover multiplication and addition overflow on native/i686
without allocating large buffers. Public fixtures cover occurrence/no-occurrence,
nested multi-part captures, many-digit tokens, unchanged raw data/identity and
unchanged ledger state. No L3 acceptance marker or whole inventory claim;
trace remains 25/487. Group-wide findings and capture admission follow separately.
