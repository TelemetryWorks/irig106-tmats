# Any-name literal raw lookup (owner Q5)

Owner Q5, 2026-11-28, ADR-0038: “exact literal lookup works for ANY name
(vendor/unknown included, returning raw text). Wildcard patterns work only
over the reviewed registry.” This slice implements the raw-name path without
requiring a registry or guessing a private name's structural grammar.

Literal comparison uses the approved INT-036 name projection (controls
omitted, edge SP removed, internal SP kept) and Chapter 9 §9.4.2 p. 9-2
ASCII case-insensitive equality of the WHOLE projected name. Values do not
participate. This does not parse index positions or canonicalize digit runs:
without private grammar, 01 is not silently read as an index equal to 1.
The existing explicit-pattern canonical-key filter remains the route for
INT-038 interpreted index identity. Neither path changes retained bytes.

The Rust method explicitly requests literal lookup; '*' and punctuation are
literal bytes here, not glob/regex operators. This chooses no additional CLI
escaping or wildcard argument grammar. Unknown groups, vendor/extension names,
standalone COMMENT and syntactically unusual names need no definitions.
No known-definition validity, uniqueness, cardinality or private path split
is asserted. A present empty framed name can be retrieved diagnostically by
an empty projected query, without becoming a valid code name. Missing-colon
regions and raw-only EOF suffixes still have no fabricated name field.

INT-037 remains in force. A document marker refuses before iteration; an
unprojectable query refuses with a query-specific cause. An affected name
produces an observable error entry with original item/ordinal/location,
including names whose visible group differs from the query. These are scan
diagnostics, not claims about the queried field's value. High-byte values do
not remove an otherwise matching name. Original raw access remains available
on all refusals. No encoding is inferred or decoded.

Results borrow the source and keep physical order, every duplicate and the
zero-based ordinal among ALL physical regions. The iterator and per-name
comparison allocate nothing and collect no index; it borrows the query too.
This is diagnostic raw access, not an effective field state, semantic absence
predicate, default or INT-031 semantic/governing authorization. It does not
upgrade record qualifications. Backing/caller-retained result accounting and
qualified-record/provenance wrappers remain separate. Debug prints only
bounded lengths/ordinals/spans/status, never query or source payload.

Independent fixtures pin unknown/private names, punctuation/one literal '*',
case/projection, distinct raw digit spellings, physical ordinals/ranges,
duplicates, empty name/value distinctions, nonmatching prefixes/suffixes,
value look-alikes, missing-colon/EOF material, query/document refusals and
foreign-name errors. A lowercase NamePartPattern fixture closes #134's nit
on both sides of ASCII case comparison. No new L3 acceptance marker is
claimed for L3-VIEW-071, whose registry-wildcard half remains unimplemented.
Core/Q22 and report rendering are unchanged; no dependencies are added.
