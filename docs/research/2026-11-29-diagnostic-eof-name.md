# Diagnostic EOF name evidence

Authority: owner-approved INT-035/036/037/042 and owner-accepted #84/#90 analyses.
106-24R1 Chapter 9 §9.4.2 p.9-2 supplies colon/semicolon structure; INT-035
retains unterminated suffixes as raw-only. INT-042 explicitly requires related
`T-1\ID:a`, `T-1\I` and `T-1\` EOF material to prevent a false absence inference,
without creating an exact item. This slice exposes their diagnostic coordinates,
not scope compatibility, presence or a new interpretation.

Interface: RawItem::diagnostic_eof_name returns an optional borrowed
DiagnosticEofName only for a substantive actual unterminated suffix at the end
of the supplied document text. The whole-document leading-marker guard comes
first, including terminated/raw-only observations. Terminated regions and silent
layout-only EOF padding produce no suffix-name evidence. The source suffix and
all framing/findings remain unchanged.

The first actual colon bounds a complete diagnostic name; its raw span/location
is retained, and text after it remains only part of the raw suffix, not a value
field. Without a colon, the entire suffix is a potentially unfinished name.
name_end reports Complete versus EofSuffix for the diagnostic literal layer.
The name uses #168's located diagnostic projection: controls omitted, name-edge
SP trimmed, high bytes/absolute offsets retained. No field/key/value is fabricated.
A complete I before ':' cannot acquire a missing D just because the region ends
at EOF; an unterminated I without ':' may have that unread remainder.

EOF here is the supplied document text boundary, not proof of session closure,
complete setup assembly or a packet/block boundary. Those source/record gates
remain external. Literal-component selection, related-family discovery and
readable-parent/unknown-separator alignment remain unimplemented. A completed
name is still diagnostic material, never a presence witness or a usable item.
No new finding, severity, wire code or record completeness is chosen. No registry
rows activate or held work resumes; #157 remains held.

Verification: literal source/name/colon spans for owner EOF examples and
multiple-colon values, no invented name/value/terminator, retained raw and findings,
all marker guards, silent padding, high/control/source-offset cases, bounded
Debug and raw borrowing. No L3 acceptance marker; scoped INT-042 integration and
intensive tests remain pending.

Four integration tests pin literal owner examples at nonzero offsets, first-colon
boundaries (including multiple colons), no actual fields/lookup matches, retained
MissingTerminator/replay, all 34 layout-only bytes, all 128 high bytes, raw padding,
all marker guards and marker bytes after layout/earlier items, borrowed lifetimes
and exact metadata-only Debug. A private unit test refuses a region outside the
actual source bounds or ending before the actual source end. Thirteen compiled
local mutants were killed: terminated evidence, missing end check, layout evidence,
high bytes as layout, last/ignored colon, either fixed end mode, removed marker
guard, relative colon offset, raw accessor dropping value, Debug leaking suffix
and ignored actual bounds. These are maintainer stable-aarch64 probes, not an
independent review or intensive-completion claim. Requirements stay 26/487.

Construction is allocation-free and linear in the supplied suffix/name extent.
The whole suffix and diagnostic name are borrowed; no payload coalescing or
second setup copy occurs. Results contain no core owner. Retained view/control
and source storage still need managed accounting, with no whole-reader/RSS claim.
