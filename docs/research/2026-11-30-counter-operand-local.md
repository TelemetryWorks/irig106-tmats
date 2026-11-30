# Per-candidate raw decimal local reads (#210 stage 4)

Design/tests before implementation. Authority: the [source contract](2026-11-30-counter-operand-source-contract.md)
#210, [fresh source scan](2026-11-30-counter-operand-candidates.md) #212 and
[managed inventory](2026-11-30-admitted-counter-operands.md) #213. The last was
independently APPROVED at f000120c and merged. Signed INT-035/038/039/040/041/055;
MNF (1–8), MML (1–9999) and WP fixtures: 106-24R1 Table 9-7 p.9-117.

A candidate method takes only DecimalRange: explicit DecimalInteger dispatch,
never numeric codes, hex, binary, float, inferred representation or a convenient
foreign token/span. Marker guard first; preserve a stored name error as a typed
Name refusal. A non-Exact relation returns the complete unchanged name read in
NotExact, never a decimal result, Missing, absence, default or scope verdict.
Only an exact name uses its original framed value span and receiving document.
Read that raw span freshly through the approved read_decimal_local range path.
MissingValueSpan is a defensive construction inconsistency, never a Missing
field/default result. Decimal guard/checked errors remain typed refusals.

The Exact variant means the NAME was exact, even if its local data is Invalid
or Unavailable. Keep each independent Accepted/Unavailable/Invalid result, raw
and canonical pointers, warnings and original locations. Never select, dedup or
erase another occurrence, assume SingleEntry, certify Explicit/usable N, or
promote NoExact to Missing/default. An Accepted result proves only the local
caller-supplied range check, not that the range/definition/edition is reviewed.
Unresolved name evidence still needs prefix and qualified candidate-completeness
analysis. Applicability, defaults, basis and record association/INT-031/034/048
eligibility remain separate; no singular resolver, aggregate summary or counter
pass is introduced. INT-066 A rewriting stays out of scope unchanged.

No allocation or retained local result array: callers may inspect every lazy or
admitted candidate independently, with no ledger mutation or source copy. Results
borrow the original document and can outlive temporary candidate/iterator controls;
retaining/collecting result controls needs separate managed accounting in the
same aggregate domain. A private raw-reader seam pins exact document/span/range,
no read for non-exact/error names, and propagation of checked local refusals.
It is not a public substitute reader or source proof factory.

Tests first: duplicate 02, bad/empty/opaque values, accepted endpoints, range
failure after canonicalisation with warnings, SP-only unavailability versus
proved TAB/control/high-byte/sign/TooLong failures, distinct non-exact probes,
query/range-specific MNF/MML reads, foreign equal-content source pointers,
iterator-control release and bounded Debug over 1 MiB. Fold #213 reviewer O10/O12
fixtures into this slice: reordered own entries and equal-content separately
allocated nonempty mappings must refuse with exact rollback. O11 remains
redundant once physical header identity is established.

Registry/source/comparison/checkpoint hashes stay fixed; rows remain inactive.
No new dependencies, workflow names, L3 claims or interpretation.
