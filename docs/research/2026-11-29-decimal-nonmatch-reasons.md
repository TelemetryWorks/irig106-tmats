# Typed raw decimal nonmatch evidence

Authority: the coordinator's requested follow-up to #161, owner-signed
INT-055's raw-byte/ten-digit policy and INT-041's independent-failure guard.
The #96 time-choice development analysis and #90 availability analysis are
owner-accepted; this changes no interpretation, dispatch or field-state rule.

`inspect_raw_decimal` returns RawDecimalRead::Token or ::NoToken. Guards retain
the existing typed bounds/document-marker errors. Success still borrows the
original raw/canonical slices with the same warning and checked-u64 behavior.
NoToken retains the raw span, explicit caller representation tag, ASCII digit
count and a fixed seven-slot category summary:

| Kind | Evidence/location |
|---|---|
| Empty | Actual supplied raw span is zero-length, not an absent attribute. |
| TooLong | More than TEN raw ASCII DIGITS before zero stripping; whole raw span. |
| LeadingBlank | Entire contiguous raw SP prefix at the selected value start. |
| Control | First 00–1F/7F byte. |
| Sign | First raw '+' or '-' byte, wherever it occurs. |
| NonDigit | First other ASCII nondigit, including SP outside the initial prefix. |
| HighByte | First 80–FF byte, without decoding. |

TooLong is deliberately a DIGIT-count fact, not merely raw byte length: a
leading SP plus ten digits is eleven bytes but does not prove eleven digits.
It still has no token (LeadingBlank). A prefix plus eleven zeros keeps BOTH
LeadingBlank and TooLong. Controls/signs/high bytes after the first error or
after the tenth digit remain represented. Controls are never omitted to find
a leading blank. Leading SP runs and all-SP values remain source facts only;
no trimming, inferred numeric zero or field validity is introduced.

Every present category is retained simultaneously, with the FIRST representative
byte (or the prefix/whole/empty span as above). This is complete category evidence
for later classification, NOT an exhaustive offending-byte/run or report-finding
list. Existing raw bytes/character/high-byte diagnostics remain available. The
field layer still applies INT-041/055 precedence, metadata/basis/range/enum and
multiplicity/default/condition rules. LeadingBlank is not itself an unavailable
field verdict, nor do the other Rust categories choose severity/catalogue,
Strict/Quiet membership, report ordering or semantic/governing authorization.

Both APIs share checked raw-span access and the detailed kernel. The existing
raw_decimal_token method preserves Result<Option<Token>> and its fast rejection
of raw spans longer than ten bytes, after marker/bounds guards. Short legacy
reads map NoToken to None. Detailed inspection explicitly visits the entire
selected span, O(raw length), so it can retain later independent defects. No
new throughput/CPU threshold is selected. Empty or damaged input cannot become
a successful token through either API.

No source-sized allocation or copied payload: reasons occupy seven optional
spans, scalar metadata and fixed-size iterator state. Retained summaries/results
need their own managed-domain accounting; source backing is separate. Debug is
bounded metadata only, not the reason array/payload or a stable wire format.
No registry row is activated. #157's storage answer/build stays held.

## Verification and scope

Literal reason/span/count tables cover empty, repeated leading SP, all-SP,
controls before SP, repeated controls/signs/nondigits/high bytes, mixed defects,
ten digits plus SP/control and eleven digits before zero stripping. A mixed
nonzero-offset case retains TooLong, LeadingBlank, Control, Sign, NonDigit and
HighByte together, including late defects. A literal 256-byte ASCII class table
pins every middle-byte reason independently of implementation predicates.
Successful borrowing/warnings and guard locations stay pinned; #161's five
original tests remain unchanged. This tests INT-055's lexical evidence, not
an INT-041 field-state implementation or full L3 acceptance.

Ten compiled local mutants were KILLED: first-error early stop, byte length
used as digit count, last instead of first representative, SP-anywhere prefix,
DEL misclassification, high-byte collapse, relative instead of original offsets,
truncated prefix, lost digit count and removed marker guard. These are maintainer
stable-aarch64 probes, not an independent review or intensive-completion claim.
Field/registry/record gates remain. Requirements stay 26/487; no new L3 marker.
