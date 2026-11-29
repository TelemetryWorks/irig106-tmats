# Partial index bindings for diagnostic structural scans

L3-VIEW-058–062 and approved INT-038 define explicit bindings independently
of wildcard/CLI spelling: bind recorder x=1, leave TK1 entry n unbound, and
keep every matching source item. Source: 106-24R1 Chapter 9 Table 9-4
R-x\TK1-n p. 9-48; §9.4.2 p. 9-2 and INT-036 supply projection/ASCII case.
This slice adds no standard reading, registry vocabulary or core dependency.

`NameCandidates::with_bindings` takes an optional borrowed occurrence token
and one optional borrowed token per path index, in ordered part/index order.
None means explicitly unbound, not absent, zero, recorder 1 or a default.
Tokens use existing INT-038 canonical decimal-string identity, never integer
conversion or INT-055 field-value parsing. All-zero/very large identities
retain their existing interpretation without claiming legal index ranges.
The caller supplies tokens/metadata; no CLI parser or private grammar is added.

Before iteration, reject a supplied occurrence binding where the pattern has
no occurrence, reject a wrong index-binding slot count, and report metadata
arity overflow explicitly. These are unavailable requests, not empty success.
Count slots with checked arithmetic, not allocation sized by metadata arity.
The underlying matcher still requires a complete group/literal/path/arity
match; bindings do not permit prefix matches or extra indices.

On each successful structural match, compare only supplied bindings and keep
all original raw candidates/ordinals in source order. Values never select.
All underlying matching errors pass through unchanged, including foreign-group
encoding errors. Empty results do not prove semantic absence/defaults.
Fully bound results are cross-checked against exact-key lookup AND independent
literal expectations, never treating the cross-check alone as an oracle.

The adapter borrows tokens and the caller's binding slice, collects no index
and allocates no additional captures. Existing matcher allocations/collected
outputs remain caller-owned and unbudgeted. Core owner accounting/Q22,
record qualification/provenance and INT-031 access remain separate. This is
an explicit-reviewed-metadata diagnostic API, not the owner Q4 registry
wildcard implementation. No L3 acceptance marker is added for the unfinished
full query/qualified-record contracts; trace stays 25/487.

Independent tests cover all-unbound/partial/full/zero-match requests, empty
and high-byte values, duplicate spelling/order, all six small permutations,
no default occurrence, >u64 and long canonical identities, nested tuple
positions, each typed request refusal (including integer-only overflow),
foreign-name errors and document marker refusal. Bounded Debug omits source,
tokens and binding contents. User docs also distinguish Q5 literal spelling
from INT-038 canonical key identity, without choosing CLI syntax.
