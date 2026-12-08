An I/O-free host for source-bound setup candidates and qualified time seals.
A seal fixes the end of a candidate's setup text; it does not certify structural
completeness, clock validity, governing adoption or usable values. All byte
examples here are synthetic and hand-built.

`Host` is additive to `CoreSetupCandidate`. Use the latter for supplied,
unqualified single-channel observations; use this host for actual-reader routing,
retirement and the ADR-0043 receipt-summary recipient. One input attaches once;
no cross-file continuity or new session is inferred from a filename/boundary.
Host and its views are Send + Sync; reader-facing types have the reader's
conditional auto traits. The library remains `forbid(unsafe_code)`.

## Synthetic example: setup followed by a supported time marker

This small recording contains one setup packet and a following time packet.
With an explicit layout premise and a labelled caller assertion of session start,
tmats retains the original setup text and reports an initial time-boundary seal.
The bytes establish packet facts; the seal composition is tmats policy.

```text
setup, 32 bytes:
25 eb 00 00 20 00 00 00 08 00 00 00 09 00 00 01
00 00 00 00 00 00 56 ec 0e 01 00 00 41 3a 62 3b

time, 36 bytes:
25 eb 09 00 24 00 00 00 0a 00 00 00 06 00 00 11
00 00 00 00 00 00 62 fc 11 00 00 00 00 00 00 00
01 00 00 00
```

**Standard says** (RCC 106-24R1; offsets restart in each packet):

| Offsets | Bytes explained | Standard reference |
| --- | --- | --- |
| 0–1; 2–3 | Sync 25 eb; setup channel 0, time channel 9 | [Ch11 §11.1 p.11-1 (little endian), §11.2.1.1 a–b p.11-5](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=13) |
| 4–7; 8–11 | Packet sizes 32/36; DATA sizes 8/10 | [Ch11 §11.2.1.1 c–d pp.11-5–6](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 12; 13; 14; 15 | Data Type Versions 09/06; channel sequence 00; flags 00 (no secondary header, no DATA checksum); types 01/11 | [Ch11 Table 11-4 p.11-6, §11.2.1.1 f–h pp.11-8–9](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=14) |
| 16–21; 22–23 | RTC zero; primary checksum 56 ec / 62 fc | [Ch11 §11.2.1.1 i–j pp.11-9–10](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=18) |
| setup 24–27 | RCCVER 0e = RCC 106-22; SRCC 1; FRMT 0; reserved zero | [Ch11 §11.2.7.2 a / Figure 11-34 pp.11-50–51](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=59) |
| setup 28–31 | Original ASCII text A:b; | [Ch11 §11.2.7.2 b, p.11-51](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=59) |
| time 24–27 | SRC 1, FMT 1, DATE 0, ITS 0; reserved zero | [Ch11 §11.2.3.2 a / Figure 11-12 p.11-23; ITS p.11-24; selector definitions p.11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| time 28–33 | Day-format words: zero subseconds/time and day 001 | [Ch11 §11.2.3.2 a / Figure 11-13 p.11-25](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=33) |
| time 34–35 | Two zero filler bytes; no checksum bytes declared | [Ch11 §11.2.1.4 pp.11-11–12](https://github.com/TelemetryWorks/rcc-106-standards/releases/download/106-24R1/chapter11.pdf#page=20) |

**tmats policy / why:** [INT-045](https://github.com/TelemetryWorks/irig106-tmats/blob/main/docs/INTERPRETATIONS.md#int-045)
and [ADR-0042](https://github.com/TelemetryWorks/irig106-tmats/blob/main/docs/adr/0042-phase-trust-c.md)
compose framing, marker and checksum support with the asserted start and prefix.
The standard's packet layouts alone do not select that composition. The setup's
literal RCCVER does not override the caller's explicit physical layout premise.

**What tmats reports:** one retained candidate, original text, and an initial
seal. The caller makes each actual read; tmats projects its original Result once.

```
use irig106_tmats::{core_host::{Context, Finding, Host, PacketLayout, Premise}, ManagedBudget};
use irig106_core::{BlockPool, PacketBuf, WholePacketReader, WholePolicy, BLOCK_BYTES};
use std::{io::Cursor, time::{Duration, Instant}};
let setup = [0x25,0xeb,0,0,0x20,0,0,0,8,0,0,0,9,0,0,1,
             0,0,0,0,0,0,0x56,0xec,14,1,0,0,b'A',b':',b'b',b';'];
let time = [0x25,0xeb,9,0,0x24,0,0,0,10,0,0,0,6,0,0,0x11,
            0,0,0,0,0,0,0x62,0xfc,0x11,0,0,0,0,0,0,0,1,0,0,0];
let wire = [setup.as_slice(), time.as_slice()].concat();
let pool = BlockPool::new(4 * BLOCK_BYTES).unwrap();
let mut packet = PacketBuf::new(pool.clone()).unwrap();
let mut reader = WholePacketReader::stream(Cursor::new(wire), WholePolicy::new(), pool).unwrap();
let premises = [Premise::supported(PacketLayout::V24R1, None, "explicit synthetic layout")];
let context = Context::explicit(&premises);
let mut budget = ManagedBudget::default();
let mut host = Host::admit(&context, Some("caller-asserted session start"), 2, &mut budget).unwrap();
{
    let mut scope = host.try_scope(&mut reader, &mut packet, None, None, &mut budget).unwrap();
    for _ in 0..2 {
        let (reader, packet, _) = scope.read_access().unwrap().into_parts();
        let actual = reader.next_packet_into(packet, Instant::now() + Duration::from_secs(2));
        let mut pending = scope.project(&actual).unwrap();
        pending.try_apply(&mut budget).unwrap();
        for change in pending.changes().unwrap() {
            let _original_event = change.event();
        }
    }
}
assert_eq!(host.record_count(), 1);
let record = host.record(0).unwrap();
assert_eq!(record.text_spans().flatten().copied().collect::<Vec<_>>(), b"A:b;");
assert!(record.has_finding(Finding::InitialSealBoundary));
assert!(record.seal().is_some());
assert!(!record.is_active()); // payload is still retained; only membership retires
assert_eq!(host.managed_bytes(), Some(budget.charged()));
```

## Explicit refusal and reporting scope

A refused setup admission leaves the same delivery pending and the exact ledger
unchanged. Relieve the budget explicitly and retry that Pending; never re-read,
re-project or skip it. AllocationFailed is likewise retryable after relief.
ActiveCapacityExceeded is permanent for the scope: abandon and rescan with a
larger initial ceiling. `active_limit` has no default; size it for simultaneous
unsealed initial/update phases, not the number of channels. Zero is valid but
cannot admit an owner. Dropping a scope is neither EOF nor permission to attach
another reader. An actual core refusal instead needs `permit_core_retry` and a
new labelled actual core call.

```no_run
use irig106_tmats::{core_host::{Error, ErrorKind, Pending}, ManagedBudget};
fn attempt<R: std::io::Read>(pending: &mut Pending<'_, '_, R>, budget: &mut ManagedBudget)
    -> Result<(), Error>
{
    match pending.try_apply(budget) {
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::BudgetExhausted => {
            // Caller-selected explicit relief, not a library retry loop/default.
            budget.try_set_limit(64 * 1024 * 1024).unwrap();
            pending.try_apply(budget).map(|_| ())
        }
        Err(e) => Err(e), // preserve source and choose the documented next action
    }
}
```

[ADR-0041](https://github.com/TelemetryWorks/irig106-tmats/blob/main/docs/adr/0041-bounded-host-provenance-summaries.md)
qualifies summaries as bounded and loss-separated. ExactEof is Supported,
labelled **unconfirmed, last packet**, never Passed; PacketInfo and the summary
retain its unconfirmed-size evidence. Under
[ADR-0043's coordinator derivation](https://github.com/TelemetryWorks/irig106-tmats/blob/main/docs/adr/0043-recording-receipt-summary-recipient.md#retirement-observation-scope-coordinator-derivation)
(confirmed 2026-12-03, reported to the owner, NOT owner-approved), exactly these
retired reporting exclusions apply: retired non-S owners cease generic events;
after Q resolves and S hands off, later no-text join facets/witnesses freeze;
terminal is one qualified context cause, applied only to current A/Q/S targets.
Positive, negative and unavailable first link resolutions remain inspectable.

Memory A covers actual managed capacities and simultaneous peaks, not RSS or
allocator overhead. Use one aggregate ledger and its external lock across each
operation; caller-owned configuration/exports and the core pool need their own
charges. Drop does not refund: only after actual destruction may the caller
explicitly release managed_bytes. Q22 retains no core credits and copies setup
text once. Q9 guarantees zero allocations on successful no-text/terminal/return
paths for the admitted reader/pool/fixture, not arbitrary `Read` implementations.
D1 dispatch/changes has no old-text, archive or total-Q term: incoming bytes/maps,
new frames, active phases and only actually changed late links determine work.
Premises resolve once on Host admission, with O(1) cached binding per delivery.
Explicit record/range/archive traversal is output-sensitive, outside dispatch.

## Borrow and conditional thread-safety controls

Live views exclude mutation and cannot escape their Host:

```compile_fail,E0502
use irig106_tmats::{core_host::{Host, Context}, ManagedBudget};
fn overlap(h: &mut Host<'_>, b: &mut ManagedBudget) {
    let records = h.records();
    let _exclusive = &mut *h;
    println!("{}", records.count());
}
```

A non-Send/non-Sync source cannot be smuggled through a reader-facing loan:

```compile_fail,E0277
use irig106_tmats::core_host::Scope;
struct Local(std::rc::Rc<()>);
impl std::io::Read for Local {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> { Ok(0) }
}
fn send<T: Send>() {}
send::<Scope<'static, 'static, Local>>();
```

```compile_fail,E0277
use irig106_tmats::core_host::Scope;
struct Local(std::rc::Rc<()>);
impl std::io::Read for Local {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> { Ok(0) }
}
fn sync<T: Sync>() {}
sync::<Scope<'static, 'static, Local>>();
```

```compile_fail,E0277
use irig106_tmats::core_host::Pending;
struct Local(std::rc::Rc<()>);
impl std::io::Read for Local {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> { Ok(0) }
}
fn send<T: Send>() {}
send::<Pending<'static, 'static, Local>>();
```

```compile_fail,E0277
use irig106_tmats::core_host::Pending;
struct Local(std::rc::Rc<()>);
impl std::io::Read for Local {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> { Ok(0) }
}
fn sync<T: Sync>() {}
sync::<Pending<'static, 'static, Local>>();
```

```compile_fail,E0277
use irig106_tmats::core_host::ReadAccess;
struct Local(std::rc::Rc<()>);
impl std::io::Read for Local {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> { Ok(0) }
}
fn send<T: Send>() {}
send::<ReadAccess<'static, Local>>();
```

```compile_fail,E0277
use irig106_tmats::core_host::ReadAccess;
struct Local(std::rc::Rc<()>);
impl std::io::Read for Local {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> { Ok(0) }
}
fn sync<T: Sync>() {}
sync::<ReadAccess<'static, Local>>();
```

A view cannot escape destruction of its Host:

```compile_fail,E0515
use irig106_tmats::{core_host::{Context, Host, Record}, ManagedBudget};
fn escape<'a>(ctx: &'a Context<'a>, budget: &mut ManagedBudget) -> Record<'a> {
    let host = Host::admit(ctx, None, 1, budget).unwrap();
    host.record(0).unwrap()
}
```

Views have no public snapshot/Clone operation:

```compile_fail,E0599
use irig106_tmats::core_host::Record;
fn snapshot(record: Record<'_>) { let _copy = record.clone(); }
```

Pending deliveries likewise have no Clone operation:

```compile_fail,E0599
use irig106_tmats::core_host::Pending;
fn duplicate<R: std::io::Read>(pending: Pending<'_, '_, R>) {
    let _copy = pending.clone();
}
```

A Send-only reader does not make a reader-facing loan Sync (the positive
Send pin for this reader shape lives in the integration test):

```compile_fail,E0277
use irig106_tmats::core_host::Scope;
struct SendOnly(std::cell::Cell<()>);
impl std::io::Read for SendOnly {
    fn read(&mut self, _: &mut [u8]) -> std::io::Result<usize> { Ok(0) }
}
fn sync<T: Sync>() {}
sync::<Scope<'static, 'static, SendOnly>>();
```
