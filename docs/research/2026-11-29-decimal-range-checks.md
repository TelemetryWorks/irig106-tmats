# Decimal inclusive range primitive

Authority: owner-approved INT-055 Option A (2026-11-25), and its owner-accepted
#96 development analysis. 106-24R1 Chapter 9 Table 9-4 supplies NSB 0–13
p.9-33, TK1 1–65535 p.9-48 and R\N 1–65536 p.9-32; these are source-fixed
test fixtures, not runtime metadata or registry activation. The owner policy
requires range checks after canonicalisation and preserving the spelling warning
if the range fails. No new interpretation or owner choice is made here.

DecimalRange validates caller-supplied inclusive u64 bounds: min > max refuses
with InvertedBounds, while equal bounds define a singleton. Constructor success
proves order only, not that a definition/edition supplies the range. Private fields
prevent constructing an inverted range through safe public APIs.

RawDecimalToken::check_range borrows the accepted token, uses its existing
checked canonical-digit-to-u64 conversion and compares inclusively. Below/Above
are local relation results; they prove a field range failure only with the correct
reviewed definition/bounds. Within is NOT Explicit, enum membership, applicability,
basis, scalar cardinality or usable-record authorization. No absent/unavailable/
Invalid syntax can enter through this token-only API. No clipping, narrowing,
source changes, allocation, ledger mutation or warning suppression occurs. Raw
bytes, canonical digits and warning remain readable on the original token after
every result. Numeric enumeration tokens still require their reviewed member set.

Every privately constructed 1–10-digit token fits u64. The existing checked
conversion is retained defensively: an unexpected failure returns a typed
UnrepresentableToken error, never a wrapped/default number or data verdict.
No test claims this unreachable error is covered through a valid public token.
Full-width bounds, including u64::MAX, need no max+1 or subtraction arithmetic.
Retained result/owner control still needs managed accounting.

## Verification and remaining scope

Three tests use literal endpoint/neighbour oracles for the cited ranges, warning
and source-pointer preservation, singleton/full-width integer bounds and reversed
requests. API-only values above u32::MAX are explicitly not field-definition
claims. Seven compiled local mutants were killed: equal bounds rejected,
reversed bounds accepted, either endpoint excluded, Below/Above converted to
Within, and u32 narrowing. These are maintainer stable-aarch64 probes, not an
independent review or intensive-completion claim.

No new L3 acceptance marker: L3-VIEW-038 still needs reviewed dispatch, enum
membership and effective-field integration before yielding Explicit. Other
range/condition/default/multiplicity/record gates remain. Requirements stay
26/487. No registry rows activate; #157's storage answer/build stays held.
