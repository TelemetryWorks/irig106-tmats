# Occurrence-prefix exclusion proof (alignment slice 4a)

This is the FIRST small part of #172 slice 4, not completion of damage recovery.
Authority: owner-signed INT-035–042, accepted #84/#86/#90 analyses and the #172
review reminder: do not turn an interim analysis refusal into cannot-evaluate
for a scope already excluded by a proved readable prefix. The T-x\ID presence
example is 106-24R1 Chapter 9 Table 9-3 p.9-18 (T-x\AN1 condition); D-x\WP-y-n-m-e
is Table 9-7 p.9-117. Recovery follows the signed INTs, not invented table grammar.

## Proof implemented before a scope may use it

Use the actual framed diagnostic name, or #169's diagnostic name of a substantive
raw-only EOF suffix. INT-035 first-colon framing and INT-036 whole-name projection
remain unchanged. A missing-colon terminated region has no name. Leading markers
refuse before any None result. EOF evidence never becomes a field or key.

The caller supplies reviewed NamePattern metadata WITH an occurrence. No default
occurrence or grammar for unsupported groups is inferred. The first surviving
ASCII byte can contradict the declared group's literal; a high byte cannot.
This comparison is only a necessary prefix condition, not group recognition.

A readable occurrence is proved only by this projected prefix:

1. Exactly the declared one-byte ASCII group, case-insensitive.
2. An actual '-', followed by a nonempty INT-038 digit projection.
3. An actual '\' closes that token BEFORE any high byte or extra '-'.

The raw interval immediately after '-' through the closing '\' is the token.
Controls inside it are omitted by IndexToken but retained in the raw span. SP
is not trimmed; zero/out-of-domain/>u64 identities are not filtered. An empty or
non-digit token has a located slot but no canonical fact. A high byte before the
closing '\' could hide a separator or more digits, so it gives no token-position
proof. Wrong header arity gives none. Without '\', an EOF token could acquire
more digits (T-1 could become T-10), so no occurrence is asserted.

Bytes AFTER that clean '\' cannot erase/extend the preceding token. Thus T-1\I,
T-1\ID:a at EOF, T-1\I<FF>D:a; and D-1\WP-1-1-2:v; keep occurrence 1 even when
suffix completion, separator alignment or index arity remains unresolved.
No later token is borrowed into the header. This prefix fact alone is sufficient
to exclude occurrence 2, irrespective of later analysis readiness. It does not
prove that the remaining name belongs to the requested literal family.

## Narrow API and remaining work

Return borrowed metadata plus optional located occurrence span/token. Comparison
returns ExcludedGroup, ExcludedOccurrence or NoContradiction. NoContradiction
includes an unproved/unusable occurrence and means NOTHING about family
compatibility, coverage, presence/absence or cannot-evaluate. In particular it
must not be promoted to a final scoped unknown or counter pass. Query tokens
supply identity only, not evidence from another document. Views borrow source,
not temporary patterns/items; they allocate nothing. Retained views/control and
backing must still be accounted by their aggregate owner; there is no new owned
collection/admission or hidden Vec in this sub-slice.

Fresh ASCII exact-family counter relevance stays #173's separate gate. Do not
use this prefix proof to import EOF or damaged-literal wildcard evidence into
INT-040 membership. Existing #167/#170 literal compatibility remains diagnostic,
with separator splits still unassigned until proved. Subsequent slice-4 parts
must add per-path parent proofs and managed unassigned rule-level retention,
then #172 slice 5 composes scoped presence. No suffix alignment, semantic role
mapping, hypothetical scope enumeration, new interpretation or registry activation.
#157 and human-review gates remain held. No L3 acceptance/completion claim.

Verification: wrong-arity/damaged/EOF suffixes with a clean header exclude
a contradictory occurrence before suffix analysis; high bytes in the header,
missing '\', bad header arity and invalid tokens never yield a fact. Exact raw
spans/borrows at nonzero offsets, controls/zeros/>u64, all high-byte positions,
ASCII case on both sides, marker-before-None, value isolation, raw EOF integrity,
source/replay preservation and exact bounded Debug. Independent literal digit/control/group tables and byte-by-byte source header
partition rules provide oracles. All 128 high bytes are swept before/after the
closing separator and at the first name position.

Local verification: seven focused tests, all 353 workspace tests, fmt, Clippy and
rustdoc with warnings denied, trace check and diff check pass. Sixteen compiled
mutants are killed: accepting header high bytes/extra hyphens, treating leading
high bytes as a group contradiction, wrong token bounds, case-sensitive/raw
rather than projected headers, lost exclusions, fixed-width identity, payload
Debug, lost EOF path, wrong group literal, token-SP stripping, EOF as separator
and scanning value bytes as name. Requirement coverage stays 26/487; native
verification does not replace cross-platform/MSRV CI or independent proof review.
