# Counter operand binding descriptor (first #210 code slice)

Authority: independently APPROVED content and merged [#210 contract](2026-11-30-counter-operand-source-contract.md)
at 87cc3682. This implements metadata validation only, without a source scan,
candidate inventory, local value read, effective field/default or usable N.
Counter roles remain caller-supplied reviewed metadata, not authenticated by
constructor success. Context: 106-24R1 §9.4.2 p.9-2, §9.5.1 a pp.9-5–6;
MNF\N mapping fixture Table 9-7 p.9-117. G\106 and R-x\TK1-n shapes cite
Tables 9-2 p.9-10 / 9-4 p.9-48 and are API-shape oracles, not counter claims.

## Design and tests before code

CounterOperandBinding borrows the original `(AsciiIndexPosition, query index)`
slice and NamePattern, retaining explicit logical parent arity and input order.
Validate checked complete slot count (part arities plus occurrence), then all
pair position/query bounds in input order, duplicate counter positions in
lexicographic ordinal order, and finally complete count equality. Every declared
counter position must occur exactly once. Logical query positions may repeat
or remain unused; no bijection, first-property authority or governed-index guess.

Reuse the existing pure CounterIndexSelection declared-position check and the
NamePattern checked index-count helper. Only the former's crate-private visibility
changes; its body and existing selector behavior remain identical. No source,
registry or semantic role approval is gained from descriptor validation. Partial/
constant forms outside the #210 domain refuse as request errors, not Invalid
TMATS. No allocation, metadata-arity-sized loop, key/capture or ledger mutation.
Work follows actual metadata parts/pairs; duplicate checking is quadratic in the
actual supplied mapping slice with no throughput claim. Retained metadata/control
and backing remain caller accounting in the aggregate managed domain.

Six integration tests and a native/i686 unit were written before implementation;
the initial integration compilation fails because exported types do not exist.
The library arithmetic unit is wired in with the implementation module. Oracles:

- Literal MNF mapping in intentionally unsorted order retains exact mapping
  pointers/values and pattern shape. MNF/N literals never become slots.
- Every mapping ordinal checks undeclared part/slot/MAX positions then query
  bounds; invalid occurrence on a zero-slot pattern refuses.
- All basic pair errors precede duplicate/count checks, three repeated positions
  report first pair (0,1), and missing complete slots refuse without repair.
- Repeated/unused logical slots, zero-index shape, usize::MAX logical arity and
  MAX-1 versus MAX query positions distinguish valid bounds without large work.
- 32 small synthetic metadata shapes and all 24 permutations of the MNF mapping
  independently pin complete position coverage and original input order.
- Exact/bounded Debug for a 10,000-byte synthetic metadata literal and 512
  mappings, without formatting either array. These stress shapes are API-only,
  not statements that the corresponding altered names are legal definitions.
- Checked sum overflow, occurrence-add overflow and representable usize::MAX
  totals refuse before hypothetical slot enumeration, using tiny real metadata
  slices in the existing required native/i686 library job without job changes.

No actual scoped-query length is checked here because no source owner is supplied.
That guard belongs to the next reviewed source-selection slice, after the marker
check and before every data/no-name result, as #210 specifies. All later source,
record/rule/basis/effective-operand/default/candidate-completeness gates stand.
No L3 marker, row activation or comparison/checkpoint change. Counter rewriting
remains outside this work under all signed INT-066 A conditions.
