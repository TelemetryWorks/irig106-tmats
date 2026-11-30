# Composed local decimal read

Authority: owner-approved INT-041/055 and owner-accepted #90/#96 analyses.
The approved #161–165 mechanisms already implement raw grammar, independent
failure precedence, canonical range and numeric membership. This slice composes
them; it adds no interpretation, table definition, report code or severity.

DecimalLocalRule is an explicit caller-selected constraint: either validated
inclusive bounds or a borrowed nonempty numeric code set. Its private constraint
selects DecimalInteger or NumericEnumerationCode before reading the value; this
is dispatch from supplied metadata, never a guess from bytes. Neither this type
nor its constructor proves reviewed definition/edition/basis. Excluded/unknown
representations must not be routed here. An empty code list refuses at rule
construction as a request error, not a verdict on any source data.

read_decimal_local applies the existing document-marker/bounds guard, raw
inspection and INT-041/055 syntax precedence. Only a token reaches its selected
constraint check. Local Accepted retains that token after success; Invalid keeps
either complete lexical category evidence or the token with its failing range
relation / nonmembership reason. Noncanonical warnings remain available on a
constraint failure. Leading-SP-only Unavailable retains its evidence and does
not become Missing/default. Raw controls are never projected into a number.

These local outcomes are NOT the five-state effective-field result or a sixth
field state. Accepted is not Explicit. Correct reviewed metadata/basis, scalar
cardinality, presence, applicability/conditions, defaults, record qualification
and INT-031 authorization remain separate. Known duplicate fields cannot be
selected by calling this one-span mechanism. Range/member failure proves data
Invalid only under the correct reviewed constraint. Token and checked-operation
errors stay typed refusals, not Missing or silent data verdicts.

The method allocates nothing and moves existing tokens/evidence without copying
payload or changing the ledger. Results borrow the document, not the caller's
code set; a test drops that set before inspecting the result. Rule Debug reports
bounds or code count only, never the potentially large list. Result Debug uses
existing bounded token/evidence formatting. Retained rules/results/control and
backing still need managed-domain accounting; no whole-reader bound is claimed.

## Verification and scope

Literal source/spans pin NSB 014 above 0–13 (Table 9-4 p.9-33), padded zero
locally accepted there, leading-SP-only unavailable and SP+TAB Invalid. TK1 00
is below 1–65535 (p.9-48). SHTF 02/03 match/fail the numeric 0/1/2 set (p.9-51),
retaining warnings; a separately labelled sparse-set API fixture pins holes.
Both rule branches test raw damaged/empty/blank/eleven-digit syntax without
repair. Request/marker/bounds errors, representation tags, pointer/warning
retention, set lifetime and bounded rule Debug are pinned.

Nine compiled local mutants were killed: Below/Above accepted, either rule
selecting the wrong representation, ignored caller code set, either wrong
syntax/unavailable mapping, empty set accepted and Debug dumping code metadata.
These are maintainer stable-aarch64 probes, not independent review or intensive
completion. No L3 acceptance marker; requirements remain 26/487. No registry row
activates; #157's storage answer/build remains held.
