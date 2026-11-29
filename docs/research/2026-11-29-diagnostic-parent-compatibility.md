# Diagnostic parent compatibility primitive

Authority: owner-approved INT-038/040/042 and owner-accepted #86/#90 analyses.
INT-040's signed clarification defines compatibility as no contradictory readable
canonical parent position, with unknown positions imposing no restriction. The
106-24R1 Chapter 9 §9.5.1 a p.9-5 and Table 9-7 p.9-117 provide the scoped
counter context; the malformed-name compatibility policy is owner interpretation.
No new source grammar, member rule or counter definition is selected here.

Planned interface: compare caller-aligned optional readable IndexToken references
with a requested canonical parent tuple. Some(token) contributes a readable fact;
None means the position is unknown, never zero/default/wildcard syntax. Any known
contradiction excludes this scope despite other unknown positions. Compatible is
NOT uniquely bound or complete evidence: all-unknown facts remain compatible,
so unassigned evidence cannot be ignored for absence or counter success.

Both input arrays must have the declared same arity; shape mismatch is a typed
request refusal, not incompatibility, empty success or a guessed zip alignment.
For wrong-arity or separator-hiding source damage, the caller must first retain
only positions whose mapping is unambiguous and put None elsewhere. This helper
does not derive that map, infer parents, test literals or enumerate completions.
Original source arity failure remains unassigned rule-level evidence. A caller
error constructing the arrays does not waive that guard.

The #86 signed D-1\WP-1-1-x-2 example supplies readable parents (1,1,1,unknown),
not (1,1,1,2): the final 2 is governed-position evidence and cannot substitute
for the unknown parent. Canonical identity uses existing IndexToken Eq without
fixed-width conversion; zero/out-of-domain identities remain evidence without
range approval. Existing raw bytes/findings stay on input tokens unchanged.

Verification plan: literal supplied-position example, every known-contradiction
position versus unknowns, canonical zeros/large/control spellings, tuple-order
and arity refusals. No allocation, new field/presence state, scope enumeration,
source association or record qualification. Literal families, same-record evidence
and reviewed position mapping remain caller obligations. No L3 acceptance marker
or registry activation; #157 remains held and intensive tests stay pending.
