# Borrowed inclusive-bound digit views — compact-gap prerequisite

Authority: owner-signed INT-038 canonical decimal identity, reviewed #186
numeric comparison and #187 witness inventory, 106-24R1 Ch9 §9.5.1 a pp.9-5–6
(index context), and L3-VAL-003's explicit inclusive compact bounds contract.
The [approved index/counter development analysis](2026-11-28-index-duplicate-counter-development-analysis.md)
(#86 3a1b590) requires source-sized rather than represented-value-sized work.
This slice supplies endpoint digits only, not a complete missing-interval scan.

For one retained canonical index, expose fresh fused successor digits and an
optional predecessor digit view. Zero has no nonnegative predecessor. Successor
and predecessor output canonical ASCII digits, including 9->10, 99->100,
10->9 and 100->99. The sole digit 1 has predecessor 0, not an empty sequence.
Scan for the last non-9/non-0 pivot, then lazily walk the existing canonical
bytes to emit the changed pivot and trailing zeros/nines. Carry through an
all-9 identity emits one leading 1. Borrowed canonical 10...0 loses its first
digit only when the result remains nonempty. No integer conversion or bigint,
no allocated digit string, no source mutation or rewritten IndexToken/key.

These are mathematical endpoint views, not observed members, findings, legal
ranges or counter values. INT-055 numeric FIELD VALUES continue to use their
separate raw-byte kernel. Actual rule-bound counter operands, member binding,
domain checks, compact interval collection and coverage remain separate.
L3-VAL-003 stays unmarked until the whole contract is implemented.

The iterator borrows the token, cannot outlive its source, has only fixed inline
cursor/control state and traverses supplied bytes in a bounded number of passes.
Construction and traversal allocate nothing and mutate no ledger. Any caller
materializing or retaining endpoint output must charge that retention under the
same aggregate managed-capacity budget. No work depends on numeric magnitude;
no memory/RSS bound for the whole reader is claimed. Debug policy is unchanged:
the opaque returned iterator exposes no Debug/payload formatting API.

Tests specified before code: literal carry/borrow and zero boundaries including
0/00, 1/01, 9/10/99/100, internal controls, both sides of 2^64 and 40-digit
identities; independent bounded u32 arithmetic oracle; inverse endpoint laws;
10,000-digit carry/borrow without magnitude expansion; fresh fused iterators,
nonzero offsets and original pointers/spelling/character notices/ledger intact.
All registry rows stay inactive and owner comparison artifacts/hashes unchanged.

## Local verification

Five focused tests pass, including all 10,001 bounded values and the explicit
10,000-digit carry/borrow cases. All 429 workspace tests pass; formatting,
Clippy/rustdoc with warnings denied, trace drift and diff checks pass. Marker
coverage remains 28/487; the prerequisite claims no full L3-VAL-003 acceptance.
No dependency, CI job name or owner comparison artifact/hash changes occur.

Thirteen compiled mutation probes are killed: first rather than last pivot for
each direction, wrong all-9 carry prefix, missing successor pivot increment,
wrong carry tail/preserved prefix, raw rather than projected successor positions,
a fabricated zero predecessor, missing predecessor decrement, wrong borrow
tail/preserved prefix, retained leading zero after a power-of-ten borrow, and
the single digit one becoming an empty predecessor. The production source was
restored after probing. This is mechanism evidence, not whole-reader intensive
completion, an allocator/RSS proof, a gap scan or a counter result.
