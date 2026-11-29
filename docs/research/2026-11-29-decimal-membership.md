# Numeric decimal membership primitive

Authority: owner-approved INT-055 Option A (2026-11-25) and owner-accepted #96
analysis. The fixture's SHTF 0/1/2 numeric enumeration is 106-24R1 Chapter 9
Table 9-4 p.9-51, as cited by that analysis. No new code meaning, table row,
interpretation or dispatch rule is added. Runtime registry rows remain inactive.

RawDecimalToken::check_membership borrows an explicit u64 code set, using the
existing checked canonical-digit conversion. It returns Member/NotMember for
exact numeric equality, not interval containment. Source `02` equals member 2
with its original bytes and warning retained; a later nonmembership never
suppresses the warning. The token and its source/canonical pointers are unchanged.

Request preconditions are explicit: the token has the caller-selected
NumericEnumerationCode tag and the supplied set is nonempty. Wrong tags and
empty sets refuse with typed request errors; they do not declare Invalid data.
The tag and nonempty list prove neither reviewed metadata nor the correct table,
edition, basis or code meaning. Unavailable member metadata must not be guessed
from document values or supplied as an empty set to label all values invalid.
Set order and duplicate numeric entries do not affect membership; this mechanism
does not select between conflicting meaning/definition rows or scalar candidates.

The existing conversion is checked and ten digits always fit u64; an unexpected
conversion failure remains a typed UnrepresentableToken error. It is unreachable
through current valid public tokens and not claimed tested. Full-width codes
are not truncated; values outside the lexical ten-digit domain simply cannot be
matched by current valid tokens. No extra field codes become active that way.

No allocation, collection, retention of the caller's set, source mutation or
ledger change. Work is linear in supplied set length; no CPU/throughput bound is
claimed. Existing owner-managed backing and retained result/control accounting
remain required. Member is not Explicit; NotMember proves field failure only
with the correct reviewed set/basis. Syntax, range, applicability, default,
cardinality and record authorization remain separate.

## Verification and scope

Three tests cover cited SHTF numeric fixtures and all six permutations, zero
padding with warnings on members and nonmembers, original pointer/span retention,
sparse holes, repeated/singleton sets, full-width metadata and above-u32 values.
API-only integer oracles are labelled separately from standard field definitions.
Empty-set and representation refusals preserve the original token/warning.
Eight compiled local mutants were killed: bypassed tag/empty guards, first-only,
last-only, interval substitution, narrowed token, narrowed codes and inverted
membership. These are maintainer stable-aarch64 probes, not independent review
or intensive completion. No L3 acceptance marker; trace stays 26/487. No registry
rows activate; #157's storage answer/build stays held.
