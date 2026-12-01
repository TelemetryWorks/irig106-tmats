# R2c: phase trust composition and owner questions

Status: construction contract; Q1/Q2 policy is now owner-approved as
[ADR-0042 trust C](../adr/0042-phase-trust-c.md). Historical proposals in §4
are retained as review history, not active alternatives.
Follows R2b #249 APPROVE at `4e4db262`, merged `6917924e`. The original #250 contract PR changed no source, public surface, transition
engine, registry artifact or interpretation.
The two questions in §4 were answered by the owner; final role inventory and
concrete storage/transition design still require review before consumption.
A documentation APPROVE does not select an option or supply owner sign-off.

## 1. Authority and the precise remaining gap

[INT-045](../INTERPRETATIONS.md#int-045) already requires trusted framing,
bounds and applicable marker checksums, an applicable reviewed format binding,
labelled session-start evidence and the specified phase/order guards.
[INT-034](../INTERPRETATIONS.md#int-034) explicitly distinguishes available
bytes from integrity: admitted DATA with required bytes/bounds available does
not become Incomplete merely because core reports DATA Mismatch/NotChecked or
secondary-integrity readings. [INT-051](../INTERPRETATIONS.md#int-051) defaults
to prominent findings after eligibility checks; it does not waive framing,
trust or ambiguous scope. A stronger quarantine is not selected here.

[R2a](2026-12-01-traversal-ingress.md) preserves actual traversal causes.
[R2b](2026-12-01-record-input-guard-producers.md) supplies separate original
readings, expressly not a composite trust/adoption bool. Neither rule above
names how every core size-authorization qualifier affects phase trust, or
whether an admitted but checksum-failing first CSDW is trusted enough to
establish positive SRCC-based time-seal eligibility. "Readable", "admitted",
"trusted for this proof" and "Complete text" cannot silently become synonyms.

The exact core 0.3.0 admission.rs types retain:
WithinSoft; NextHeader{offset}; StreamOptIn; and Unconfirmed(ExactEof).
Unconfirmed(ExactEof) means a delivered final frame whose declared end equals
the stable, checked source EOF, without following-header corroboration. Under
core's adapter-asserted StableSource contract, implementors exclude in-place
mutation; unchanged stamps cannot prove absence of undetectable same-size
concurrent writes. Within that contract, whole.rs checks the source stamp for
unchanged identity/size/revision before and after body delivery; this is not an
undelivered body or an arbitrary uncorroborated end. This factual admission gloss does not
select Q1's pending phase-trust mapping. StreamOptIn explicitly authorizes
oversoft non-seekable input; neither status proves payload authenticity.
These are size-admission code spaces, not physical-edition selectors.
The host must preserve them under
[ADR-0036](../adr/0036-core-reader-and-borrowed-data-spans.md) and
[ADR-0041](../adr/0041-bounded-host-provenance-summaries.md). The latter requires
unconfirmed-size/possible-loss evidence to be counted/located separately; it
does not itself decide whether a time marker may seal a phase.

No second reader/checksum computation, byte repair, invented cut, session
inference or governing fallback can resolve either gap.

## 2. Already settled: do not re-open these decisions

| Evidence | Required result and source |
| --- | --- |
| R2b supported actual time type/revision/shape, source/context revalidated | Necessary local structural support; not a whole-phase proof. Unsupported profile, revision, shape or selector stays explicitly unsupported/unavailable, distinct from a failed checksum (#248/#249). |
| Marker secondary/DATA CheckReading Passed or NotApplicable | Satisfies that individual checksum dimension: NotApplicable means none is applicable, not a successful verification. |
| Marker CheckReading Failed or Unavailable | Cannot establish the required marker-checksum trust. Preserve exact readings; never use the alternative word checksum or upgrade NotChecked. INT-045 and reviewed #248. |
| Clock source NONE | Alone never disqualifies a structurally trusted marker. Keep raw clock findings; no usable UTC/lock/calendar value is required. No new clock-value decoder (INT-045). |
| Time packet on channel 0 in 106-17+ | Separate located channel-use finding, never reclassification as setup or a hidden joining/marker-type predicate (INT-045, #248/#249). |
| No labelled asserted start, cropped/unknown initial prefix | No authoritative initial-adoption proof; no inference from offset 0/file/SRCC. A missing assertion is unavailable evidence, not an ordering violation (INT-045). |
| Initial prefix contains known non-Format1 traffic | Ordering violation with original location. Do not silently admit Format 0/2/3/4 as initial static Format1 (INT-045). |
| First initial time candidate is untrusted or unsupported | Keep the first candidate and blocker; a later good marker cannot replace it as the initial first-time boundary. Never skip an unreadable region to certify a clean prefix (INT-045). |
| First-fragment SRCC is unreadable/untrusted or not defined | Does not establish positive mid-session eligibility; do not infer it from equality or later bits. First 0/later 1 never qualifies; repeated 1 never restarts (INT-045/052). |
| Independently eligible SRCC 1 update, next trusted recognised time packet on any channel | Time seal under INT-045; preserve earlier blocking trust findings. The initial-only static-prefix restriction is not a mid-session interleaving ban. |
| Actual recovery/unknown source inventory | Keep source evidence; initial clean-prefix proof is unavailable where required observations are missing. Do not infer which run lost bytes or invent a cut without independent association (INT-034/045). |
| Pause, resource refusal, terminal error followed by fused None | Not clean EOF; preserve R2a's actual cause. No automatic drain or retry (INT-034, #247). |

Local marker-check composition is therefore a conjunction of actual recognised
support, matching revision, supported geometry and satisfactory applicable
packet-check readings. The source/context must be freshly bound. There is no
caller 'trusted' flag. This describes the already reviewed **local dimensions**;
it is not permission to erase admission qualifiers, missing source observations,
first-candidate ordering or first-fragment eligibility from the phase proof.

The engine must preserve independent outputs: raw join facts; local marker
support/check results; initial/mid-phase eligibility and blockers; located
boundary evidence; and later record assessments. It cannot collapse all these
into Complete, usable metadata or an old/new governing choice. INT-028/031/
048/053 retain their force. R5 keeps both premature-seal readings and the
reviewed G\SHA-on-sealed-text-alone exception; no rejoin or checksum shortcut.

## 3. Proposed construction boundary, before phase code

The actual producer, not a public candidate-adoption/from_parts interface,
will consume R2a/R2b observations in source order. Explicit session assertions
remain labelled caller provenance; exact-profile premises remain explicit
interpretation premises, never authenticated discovery or a newest-table guess.
The real R2d host connector still must establish its actual call sequence.

Keep initial-session state separate from each channel's INT-011 run and each
first-fragment SRCC update phase. Closing text never mixes channels or appends
time bytes. Later continuation does not reopen sealed text. Freeze byte-domain
identity without a second full copy; R3 owns immutable revision/framing and R4
owns structural completeness. Registry-dependent cardinality stays unavailable
until the owner export and activation gates pass. No NonAmbiguous/usable N.

Before implementation, complete a named, closed role inventory against the
owner-approved trust scope. Required roles include initial first-candidate and
first ordering/source/binding blocker; relevant per-guard first failures or
unavailable readings; and the actual sealing boundary. First-fragment evidence
already in text receipts stays linked to its original receipt. A single generic
'first bad event' is insufficient if later events introduce a different blocker.
Likewise, the three INT-011 transition witnesses do not substitute for this
phase evidence. This PR deliberately claims no final slot count while §4's
scope choices are open.

For a reviewed finite role set of size N, retain one physical witness per event
that installs at least one new role, with a role bitset and original capture
order. At most N such events can be retained: each consumes a previously unset
role. Never reset those roles within their phase or replace first evidence with
a later favourable event. Preserve original packet evidence for phase-critical
witnesses; the ADR-0041 summary is not a substitute. Do not archive every event.

Prepay all slots, phase controls, retained context backing and later output
capacity through initialization/setup processing. An ordinary time/non-setup
packet must create no channel/phase owner, Vec, sort index or positive ledger
debit. No empty new setup record is created merely because a clock packet
arrived. Many active channels require a separately reviewed atomic publication
plan: validate/count all affected owners before any published mutation, without
an allocation per marker or an unadmitted temporary pending-capture Vec.

The concrete storage review must prove how source-bound pending captures and
all target slots roll back together before a single commit. No post-commit
fallible validation, ownership-bypass constructor or unbudgeted evidence clone
is assumed. Include native/i686 checked peaks, pre-reservation charge, all
simultaneous capacities and enclosing controls; retire only previously charged
replacement backing. Source text/maps remain charged once, no second text copy
or core block retained. Drop does not refund; refusal leaves prior state and
ledger exact, no buffering, and caller retry is explicit (memory A/Q22).
The actual whole-host tests/-crate alloc/realloc gate includes source projection,
profile/phase routing, pool/refill and bookkeeping; #241's candidate gate alone
does not establish that property.

## 4. Historical ADR-0033 questions (answered by trust C)

Process: [owner sign-off and independent review](../adr/0033-owner-signoff-and-independent-ai-interpretation-review.md).
Draft author: maintainer agent. Owner choice/sign-off: **trust C**, 2026-12-01 owner local time; independent
policy input: #250 direct reviewer view, no repository artifact. These are proposals for review, not active rules.
No INTERPRETATIONS entry or accepted ADR is changed by this PR. If the
coordinator/independent reviewer can derive a row from an existing signed
clause, record that exact derivation and remove it from the owner question;
do not re-open an already selected rule. A new mapping still needs sign-off.

### Q1. Which delivered core size authorizations establish phase framing trust?

Fixture: an actual admitted packet has the exact supported profile/revision/
shape and satisfactory applicable checksums. Core still labels its size
StreamOptIn or Unconfirmed(ExactEof). Required bytes/bounds are available;
there is no independently proved missing run extent. Do those qualifications
alone withhold its use in a positive phase proof?

- **A — retain the qualification, no new size veto.** Actual completed core
  framing/bounds can support this dimension under every explicit authorization;
  retain Unconfirmed/StreamOptIn prominently and possible-loss counts separately.
  Source/prefix/marker-check gates remain mandatory; this is not authenticity.
- **B — require corroboration for oversoft phase evidence.** WithinSoft or
  NextHeader can support this dimension, while StreamOptIn/Unconfirmed withhold
  positive phase trust. Retain admitted bytes; never relabel them malformed,
  missing or cut. Cost: explicitly authorized streaming packets can prevent
  a time seal even though their bytes remain parseable.
- **C — another explicit mapping**, naming each authorization and scope.

Maintainer recommendation for independent input: A, keeping the qualifiers and
all actual source-availability gates. This consumes core's authorized bounds
without inventing a second admission policy. **Not selected.** Unknown future
variants must withhold unsupported conclusions until reviewed. The ordinary
fixed-shape time packet is small; do not claim it is routinely oversoft. Large
setup packets or unusually large declared filler/raised limits can expose this
qualification, so reachability/support scope belongs in the acceptance fixtures.

### Q2. Which packet-integrity findings withhold positive CSDW/phase trust?

These fixtures all have admitted, readable CSDW bytes under an actual supported
binding. A later marker independently satisfies its own local packet guards.
The question concerns the proof using the setup packet, not the marker's own
already-settled checksum requirements:

| Fixture | Owner mapping needed |
| --- | --- |
| Known Format1 header in the initial prefix, DATA Mismatch/NotChecked | Does it still establish the Format1 ordering fact with a separate integrity finding, or also block positive initial-prefix trust? |
| First update fragment reads SRCC 1, DATA Mismatch/NotChecked | Is the literal bit sufficient for this phase proof, or is its trust unavailable despite preserving the read 1? |
| First update fragment reads SRCC 1, only secondary checksum fails | Does this independently withhold CSDW trust, even though that checksum covers the secondary header rather than the CSDW? |

Please specify a mapping for each row (including Failed versus NotChecked
where different), rather than a generic 'untrusted' flag. Maintainer proposal
for independent input: the known header ordering fact survives DATA-integrity
findings; the positive SRCC proof requires satisfactory applicable **DATA**
checksum evidence; a secondary-only failure remains separate from that CSDW
proof. Marker checks themselves still require the selected secondary reading.
**Historical proposal; the selected trust C mapping is in ADR-0042.** Alternative: all available literal CSDW
readings remain sufficient with findings only, or require all applicable packet
checks for the positive proof; either needs explicit scope and sign-off.

Under every answer, preserve INT-034/051: integrity alone does not turn the
text Incomplete, erase it, create a missing-fragment/cut facet or silently select
an older governing description. INT-011's existing wire-joining predicates do
not acquire a checksum conjunct. Later SRCC bits never repair the first.
The cost of withholding phase trust is an unavailable positive time-seal proof,
not an invented text-validity verdict or implicit quarantine.

## 5. Acceptance after the answers and storage review

Use literal fixtures for every selected Q1/Q2 row, crossing initial/mid-session
scope, first/later fragments, actual source recovery, absent/present checksums,
failed/unavailable qualifiers and positive controls. Assert retained raw fields,
all guard readings, exact boundary locations and negative eligibility without
invented cuts/records/governing targets. Mutants that erase a qualification,
replace first evidence, conflate support with trust or route a post-stop event
into allocation must fail. Independently pin roles introduced by later events,
not just several roles on the first event.

Run old and new targets unfiltered, real-reader association and rollback tests,
and the actual-host allocation oracle when the connector is exposed. An
independent review plus the owner's relayed verbatim sign-off must be recorded
before the selected new mapping is implemented. That policy sign-off is now
recorded in ADR-0042; source-bound local readings and the synthetic guide may
proceed. The concrete named role inventory and atomic storage/source review
still gate trust-consuming transitions; no default silently completes them.

## Original #250 contract PR checks (historical)

Documentation only. No source, exports, manifests/lock, dependencies, apps,
workflows, registry artifacts or requirement markers change. All 380 relative
links and 10 anchors resolve; trace freshness and git diff --check pass.
No new executable tests or trust composition are claimed. The role-count proof,
atomic storage design and owner-policy resolution above are prerequisites,
not completed implementation or whole-host Q9 evidence.
