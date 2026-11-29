# Complete ASCII name shape probe (source-alignment slice 1)

Authority: reviewed #172 source-alignment plan; owner-approved INT-035–042 and
accepted #84/#86/#90 analyses. NamePattern remains explicit caller-reviewed
metadata. This does not activate a registry or declare a universal H/V/X grammar.
Sources reused from those reviewed records: 106-24R1 Chapter 9 §9.4.2 p.9-2,
Table 9-1 group identifiers p.9-5, Table 9-4 R-x\TK1-n p.9-48, Table 9-7
D-x\WP-y-n-m-e / D-x\MNF\N-y-n-m p.9-117, and Table 9-2 G\106 p.9-10.
The #85 recognizer inventory independently records WP's five index positions;
no row is activated by reusing its source citation or the signed example.


Interface: RawItem::probe_ascii_name_shape returns raw/name spans and one
metadata-only observation: NoFramedName, NeedsDamageAnalysis(first high-byte
span), LiteralMismatch, WrongShape, or ExactShape. Marker refusal precedes all
outcomes. NoFramedName preserves INT-035's raw-only EOF/missing-colon distinction;
the separate #169 EOF evidence path remains available.

Before ASCII inspection, any high byte anywhere in the actual name yields
NeedsDamageAnalysis, including behind a visibly foreign group. This implements
the INTERIM staging outcome in #172, not a scoped cannot-evaluate verdict for
all scopes. A later proved readable-prefix contradiction must still exclude its
scope. This slice never emits scoped presence/absence/counter results.

For ASCII names use INT-036 projection, retaining internal SP. Reuse the existing
reviewed group recognition. A readable different/nonmatching whole group gives
LiteralMismatch. With matching group, count actual path separators before aligning
path components; wrong component count gives WrongShape, without a guessed zip.
With matching path count, compare whole literal portions before their first '-'
case-insensitively, and count actual '-' slot delimiters per component. Readable
literal mismatch wins over index-arity mismatch. Otherwise actual occurrence/path
slot counts must equal the declared metadata or the outcome is WrongShape.

No index value is parsed: x, +1, blanks or empty token content can occupy a
lexically delimited slot without becoming a valid IndexToken. Literal digits
remain literal digits. Extra hyphens create extra slots rather than repairing a
sign; path delimiters are never borrowed from values. ExactShape proves only
those ASCII delimiter/literal counts, not a key, parent assignment, scope, member,
valid range, field/record state or conformity. Later readers must revalidate
source/pattern association; returned spans/outcome are not transferable proof.

The scan is driven by actual bytes, never a loop/array sized by declared arity
or index value. Path-count agreement bounds metadata iteration by source paths;
source literal bytes index metadata rather than walking a long absent literal.
No allocation, capture Vec, source/ledger change or copied payload is required.
The source and findings stay independently retained. Result Debug is metadata-only.

Verification: literal exact/bad-slot/arity/group/path cases with explicit
source spans; signed D-1\WP-1-1-x-2 shape without parent assignment; nested D/MNF/N
and literal G/106 from reviewed fixtures; case/control/blank handling; name-only
high-byte/marker gates; raw-only EOF/value look-alikes; hostile usize::MAX arity
and long literal metadata. No L3 marker: source slots, unassigned-prefix proofs,
parent alignment and scoped presence/counters remain later slices. Registry rows
and #157 remain held; intensive completion is not claimed.

Six tests now pin literal exact/bad-slot/wrong-shape/mismatch cases, both-side
case folding, empty versus absent names, raw/name spans and exact bounded Debug.
An independent build/trim/split oracle checks 1,260 generated ASCII combinations.
All 128 high bytes are inserted at each of nine name positions (1,152 cases),
including foreign-group and nonzero-offset/multiple-damage witnesses. Values
with high bytes do not taint the name probe. Every leading marker, including
FF FE 00 00, refuses before no-field cases. Replay/source remain unchanged.

Fifteen compiled local mutants were killed: missing/wrong high-byte handling,
ignored group/path/occurrence/index arity, case-sensitive or one-sided folding,
short literal acceptance, dropped bad/empty slots, raw-only promotion, name span
extended into value, relative/last damage location and hidden literal mismatch.
These are maintainer stable-aarch64 probes, not independent review or intensive
completion. Allocation freedom is established by the borrowed implementation,
not an allocator-failure experiment. No L3 marker; requirements stay 26/487.
