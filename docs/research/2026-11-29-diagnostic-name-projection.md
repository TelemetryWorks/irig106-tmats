# Located diagnostic name projection

Authority: owner-approved INT-036/037/042 and accepted #84/#90 analyses.
106-24R1 Chapter 9 §9.4.1 p.9-2 supplies the ASCII context, §9.4.2 p.9-2
supplies name/blank handling as interpreted by INT-036; diagnostic high-byte
compatibility is the owner's explicit INT-042 rule, not Unicode decoding.
No registry name, grammar interpretation or owner choice is added.

RawItem::diagnostic_code_name_projection applies the whole-document leading
marker guard before selecting the actual INT-035 framed name. Missing-colon,
empty/layout regions without a name and raw-only EOF suffixes return None; no
field is fabricated and None is not proof of absence. Present-empty names stay
Some(empty view). A marker-only raw region refuses before the None case.

DiagnosticNameProjection is a distinct borrowed type, not ByteProjection and
not accepted by existing semantic matching APIs. It checks actual source bounds,
uses the shared whole-name edge-SP/control policy and yields every surviving
byte at its absolute source offset, including unchanged 80–FF bytes. Internal
SP remains readable; controls leave gaps, never replacement spaces. Raw bytes
and their whole original span stay independently borrowed. No decoding, repair,
key construction or high-byte validity is implied. Existing character/high-byte
findings and semantic high-byte refusals remain unchanged.

Only the name-window and located-byte helpers are shared with ByteProjection;
its high-byte check still runs before name trimming. Source-marker checks are
kept both at the RawItem entry (even no-field observations) and the private view
constructor. Debug reports spans/lengths only. No allocation, source copy or
ledger mutation; retained view/control/backing still need owner accounting.
The view can outlive its temporary RawItem but cannot outlive the document.

This slice does not feed iterators into #167's slice matcher, project EOF
suffixes, split components, infer a family/parent or decide scoped presence.
Runs that might hide separators remain unassigned under INT-040; seeing a
projected name must not authorize an alignment. Those integration gates remain.

## Verification

Five integration tests pin literal source spans, high-byte preservation, raw
pointer equality, absolute offsets in a later name, exact bounded Debug, all
254 field-safe byte values against an independent control table, present-empty
versus missing fields, every marker (including FF FE 00 00's two-byte prefix),
marker-only/raw-only cases and later guarded names. A private unit test pins
actual bounds, empty-at-end and whole-source marker checks. Existing semantic
projection tests also pass after helper extraction.

Thirteen compiled local mutants were killed: high-byte/control/internal-SP
filtering, no edge trim, relative offsets, raw returning the trimmed window,
Debug dumping bytes, fabricated raw-only names, either marker guard removed,
semantic high-byte guard removed, DEL retained and actual bounds ignored.
These are maintainer stable-aarch64 probes, not independent review or intensive
completion. No L3 acceptance marker; requirements remain 26/487. Registry rows
stay inactive and #157's storage answer/build remains held.
