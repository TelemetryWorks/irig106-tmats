# INT-055 raw decimal-token grammar — explicitly selected representation

Authority: owner-signed INT-055, including the three 2026-11-25 answers and
final independent CONCUR at #51 ebd5c98; its development analysis was approved
at #96 6e98255 and accepted by the owner with all 66 analyses. This implements
a lexical prerequisite only, not the complete field-value policy or registry.

Source context: 106-24R1 Ch9 §9.4.2 p. 9-2 says value blanks are intentional;
Table 9-4 NUMBER OF SOURCE BITS **R-x\NSB** p. 9-33 gives Range 0 to 13.
The hashed archive Chapter9.pdf (SHA-256
`dfc5ebfb3e6f02f58389126863d43a45d89c7e2d0533a1c690d9537531c740cb`)
was checked for that row/code; NSB has no trailing channel index. The ten-digit
cap/zero-padding warning/raw-byte exception are OWNER policy, not a claim
that Chapter 9 prescribes this generic parser. No generated row is activated.

## Caller and grammar boundary

The caller must FIRST select a reviewed decimal-integer definition or the
numeric arm of an explicit reviewed enumeration. DecimalRepresentation is
that explicit assertion/tag, NOT a proof of reviewed definition, applied basis,
field identity or eligibility. Nothing infers this tag from source spelling.
Binary/masks/patterns, float, hex, string/date/IP, code-name indices and G\SHA
must not be dispatched here. Unknown/mixed/unreviewed metadata remains
unavailable or on its separately reviewed representation path. No built-in
metadata/dispatcher or enum membership is introduced.

`TmatsDocument::raw_decimal_token` checks the whole-document INT-037 marker
guard and actual span bounds, then accepts only 1–10 RAW ASCII digits. It
never applies INT-036 projection, trimming or decoding. The length check
precedes zero stripping, so eleven zeros produce no token. Canonical digits
borrow the original contiguous suffix, retaining one zero for all-zero input;
source bytes remain unchanged. Optional checked u64 conversion is representability
only: 9,999,999,999 fits, values above u32::MAX do not wrap or clip. It checks
no field range, applicability or enum membership.

Accepted redundant-zero spelling supplies a distinct warning-level evidence
type on the full original span. A later range/membership failure must keep it.
It sets no wire code/catalogue, Strict/Quiet behavior or bad-data-class membership.
Rust Debug shows only fixed span/tag/boolean metadata, no payload.

## Why None is deliberately not a field state

Ok(None) means NO TOKEN IN THIS RAW GRAMMAR, never Missing, Invalid, false,
zero, default or a field-level cannot-evaluate decision. In particular, leading
SP requires INT-041 unavailable composition later; independently proved control,
high-byte/syntax failures must still survive. This lexer never chooses that
precedence, interprets all-blank/multiple-defect fields or erases their evidence.
Raw candidates and existing framing/character/high-byte diagnostics stay readable.
Similarly, a token is not an Explicit/valid/unique field value; multiplicity,
reviewed local constraints, defaults, scope/basis and record qualification remain
required. Bounds/marker refusals are typed separately from grammar nonmatch.

The primitive borrows immutable document slices, allocates nothing, changes no
ledger and retains no source/query copy. Retained token/warning arrays/control
need their own domain accounting; document backing is separately retained/charged.
It does not authorize parsing an unqualified setup sequence (L3-CH10-012).
#157's owner storage answer and inactive registry rows remain untouched.

## Independent oracles and remaining work

Tests pin literal canonical strings/values/warning spans, all-zero and exact
ten-digit cases, values straddling u32::MAX, and rejection before zero stripping.
All 256 byte values are tested at start/middle/end against an independent
literal ten-byte digit whitelist. Signs, fraction/exponent, Unicode/high bytes,
controls, blanks and empty input never yield a token. Original and canonical
slice pointers prove borrowing. A general-text CR/LF projection still yields
04, but the numeric raw lexer yields no token. Leading SP with NUL/high-byte
damage keeps every original location. NSB 014 is lexically 14 with its warning
still present while the TEST independently applies the cited maximum 13; this
is not a library range-validator implementation. Bounds/usize::MAX, marker
priority/signature lengths and exact bounded Debug are pinned.

Eleven compiled local mutants were KILLED: removed/off-by-one digit cap, empty
guard removal, accepting hex, no zero stripping, empty all-zero canonical form,
u32 conversion, ignored bounds, disabled marker guard, copied canonical bytes
and lost representation tag. These are maintainer stable-aarch64 probes, not
an independent review or completed intensive INT-055 coverage.

No L3 acceptance marker. L3-VIEW-037/038/039 still need representation dispatch,
field-state/blank/error composition, ranges/enums, warning integration,
Missing/Ambiguous/default and condition handling. INT-055 gains focused kernel
tests only; its intensive development gate remains pending. Trace requirements
stay 26/487. Registry cell review/activation and semantic/assembler qualification
are not bypassed by a caller-selected raw-span lexical API.
