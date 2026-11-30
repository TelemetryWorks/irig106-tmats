# Necessary literal-family constraints (slice 4c)

Authority: #172's reviewed plan and reminder, #176/#177's approved prefix proofs,
owner-signed INT-035–042 and accepted #84/#86/#90 analyses. T-x\ID uses 106-24R1
Ch9 Table 9-3 p.9-18 (AN1's presence condition); nested D-x\MNF\N-y-n-m uses
Table 9-7 p.9-117. No registry rows or interpretations are activated.

## Request-validation fixture

After the existing whole-document marker guard, parent request errors precede
all data/no-name outcomes. BROKEN;, terminated empty/layout regions and silent
EOF padding must return the same ArityMismatch/UndeclaredPosition as an actual
name. This pins #177's optional P16 survivor. No production precedence change:
INT-037's unsupported-leading-marker refusal still precedes request processing.

## Family proof implemented here

Use the actual framed diagnostic name, or #169's actual substantive raw-only EOF
name (first actual colon/end mode unchanged). No name returns None, never absence.
The result contains negative constraints only, not automatic family compatibility.

1. A readable first-byte group contradiction excludes, as in #176/#177; a high
   first byte supplies no group fact.
2. Count actual projected '\' bytes. More than the declared path count excludes:
   unknown bytes may hide MORE separators but cannot erase readable ones. With
   no high byte and a Complete name, fewer paths also excludes (#173's exact
   literal-path-length rule). Open EOF may still acquire paths; high bytes may
   hide missing ones, so neither permits the fewer-path exclusion.
3. From the first actual '\', compare path literals in order only while every
   preceding component has no high byte. Hyphen arity/content is irrelevant to
   this LITERAL-family constraint (it cannot assign index positions). An actual
   '-' or '\' closes a literal; Complete name end also closes it. EofSuffix end
   may lack its unread remainder. Whole literal ASCII comparison is case
   insensitive; controls omitted, internal SP retained, no component-edge trim.
4. Before the first high byte, a readable mismatching literal byte excludes.
   A closed too-short literal excludes at its zero-length closing boundary.
   If a high byte arrives first, STOP; do not treat readables after it as that
   literal or align another component. A high byte even in an index can hide
   '\' (or '-'), so later apparent path boundaries are not a proof.

This deliberately does not run the component literal wildcard over a guessed
range. For example I<FF>2 may hide an index separator, so the readable 2 cannot
be assumed part of literal ID and used to exclude. D<FF>I already contradicts
ID BEFORE damage and excludes. Existing #167/#170 compatibility remains useful
only with independently established component ranges; it does not license an
invented split. No enumeration of replacements, parents or scopes is added.

ExcludedLiteral locates the first contradicting readable source byte, or an empty
span at the actual delimiter/name boundary proving a closed short literal. All
raw source and findings remain independent. NoContradiction means only that
THESE necessary tests did not exclude; it is NOT compatible, cannot-evaluate,
coverage, presence/absence or permission to ignore further damage. All proved
parent exclusions from #177 still apply before readiness/scoped composition.

## Resource, association and remaining work

Allocation-free borrowed scans, checked source arithmetic, source-driven loops.
No loop follows a numeric value/declared index arity and no projected collection
is retained. The #177 managed raw owner can expose this fresh query without
storing a pattern or changing its charge. Query state belongs to the current
item/pattern, never a transferable registry/key/record authorization. EOF stays
raw-only; counter eligibility retains its separate fresh framed/exact-literal
#173 gate. This cannot import high-byte/EOF presence evidence as membership.

This is a further small proof step, NOT full damaged-family compatibility or
slice-4 completion. Separator-hiding/partial-component analysis and aggregate
rule discovery remain pending before scoped presence. Do not map an unfinished
NoContradiction into final cannot-evaluate for scopes already excluded by a
readable family/parent contradiction. #157 and human-review gates stay held.
No L3 acceptance or intensive-completion claim.

Verification: source-independent no-name request failures; literal and
path-count contradictions with high-byte/EOF exceptions; first-colon/value
isolation; missing-literal boundary spans and nonzero offsets; wrong index arity
remaining unassigned; all high bytes before/inside/after known literal prefixes;
independent generated EOF/Complete prefix oracle; marker-before-None, unchanged
raw/semantic refusal, and unchanged source/owner ledger across fresh patterns.


The independent prefix oracle has 4,681 literal words (length 0..4 over eight
bytes) and two end modes, 9,362 cases. It uses its own CR omission/case map,
whole-name edge trim, literal starts-with comparison before FF and complete
ASCII equality. Independent 33-control and all-128-high-byte tables supplement
literal nonzero-coordinate and actual boundary-span fixtures. Index arity does
not become family identity, and numeric G\106 remains a literal, not an index.

Local verification: six family tests plus the no-name request fixture pass;
all 370 workspace tests, fmt, Clippy/rustdoc with warnings denied, trace and
diff checks pass. Seventeen compiled mutants are killed: reviewer P16's precise
no-name-before-validation move, and sixteen family variants covering lost group/
path exclusions, invalid short-path assumptions for EOF/high bytes, crossed
header/literal/index damage barriers, case/prefix/closed-short/EOF mistakes,
relative/wrong-size/wrong-part spans, internal-SP stripping and group case.
Requirement coverage stays 26/487. Native checks do not substitute for MSRV/
cross-platform CI or independent proof review; intensive completion stays pending.
