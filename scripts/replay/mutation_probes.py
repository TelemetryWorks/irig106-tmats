"""Explicit private replay qualification. Three SEPARATE scopes per mutant:
filtered replay library tests, the two actual-source integration tests, and all
doctests. Each has a process-group timeout; restoration runs even on failure.
No external C, SHA kernel or new dependency is used. Logs stay outside Git.
"""
import argparse
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import time

ROOT = Path(__file__).resolve().parents[2]
KERNEL = ROOT / 'crates/irig106-tmats/src/replay.rs'
ADAPTER = ROOT / 'crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/revision/replay.rs'
REVISION = ADAPTER.parent.parent / 'revision.rs'


def probes():
    before = '        flight.pending = bytes;'
    kernels = [
        ('R01-drop-first-byte', before, '        flight.pending = &bytes[1..];'),
        ('R02-drop-last-byte', before, '        flight.pending = &bytes[..bytes.len()-1];'),
        ('R03-drop-first-pair', before, '        if work.chunks == 1 { continue; }\n' + before),
        ('R04-drop-last-pair', before, '        if work.chunks == source.cursor().count() { continue; }\n' + before),
        ('R05-drop-suffix', before, '        if !bytes.ends_with(b";") { continue; }\n' + before),
        ('R06-exclude-GSHA', before, r'        if bytes.windows(5).any(|w| w == b"G\\SHA") { continue; }' + '\n' + before),
        ('R07-trim-layout', before, '        flight.pending = bytes.trim_ascii();'),
        ('R08-truncate-NUL', before, '        flight.pending = bytes.split(|b| *b == 0).next().unwrap();'),
        ('R09-truncate-high', before, '        flight.pending = bytes.split(|b| *b >= 128).next().unwrap();'),
        ('R10-normalize-case', before, '        if bytes.len() <= 1024 {flight.sink.write_all(&bytes.to_ascii_lowercase())?;continue;}\n'+before),
        ('R11-insert-separator', before, '        flight.sink.write_all(b"\\n")?;\n' + before),
        ('R12-duplicate-chunk', before, '        flight.sink.write_all(bytes)?;\n' + before),
        ('R13-drop-empty-valued', before, '        if bytes.windows(2).any(|w| w == b":;") { continue; }\n' + before),
        ('R14-rewrite-numeric-counter', before, '        let rewritten=bytes.iter().copied().filter(|b| *b != b\'0\').collect::<Vec<_>>();\n        if bytes.len() <= 1024 {flight.sink.write_all(&rewritten)?;continue;}\n'+before),
        ('R15-overwithhold', before, '        return Err(ErrorKind::Unsupported.into());\n' + before),
        ('R16-advance-offered', 'flight.pending = &flight.pending[n..];', 'flight.pending = &[];'),
        ('R17-repeat-acknowledged', 'flight.pending = &flight.pending[n..];', 'flight.pending = bytes;'),
        ('R18-truncated-success', 'flight.pending = &flight.pending[n..];', 'return Ok(());'),
        ('R19-swallow-error', 'let n = flight.sink.write(flight.pending)?;', 'let n = match flight.sink.write(flight.pending) { Ok(n)=>n, Err(_)=>return Ok(()) };'),
        ('R20-rebuild-error', 'let n = flight.sink.write(flight.pending)?;', 'let n = flight.sink.write(flight.pending).map_err(|e| io::Error::from(e.kind()))?;'),
        ('R21-retry-interrupted', 'let n = flight.sink.write(flight.pending)?;', 'let n = match flight.sink.write(flight.pending) { Err(e) if e.kind()==ErrorKind::Interrupted => continue, other=>other? };'),
        ('R22-retry-wouldblock', 'let n = flight.sink.write(flight.pending)?;', 'let n = match flight.sink.write(flight.pending) { Err(e) if e.kind()==ErrorKind::WouldBlock => continue, other=>other? };'),
        ('R23-zero-success', 'return Err(ErrorKind::WriteZero.into());', 'return Ok(());'),
        ('R24-zero-loop', 'return Err(ErrorKind::WriteZero.into());', 'continue;'),
        ('R25-oversized-success', 'return Err(ErrorKind::InvalidData.into());\n            }\n            work.accepted', 'return Ok(());\n            }\n            work.accepted'),
        ('R26-flush', '    Ok(()) // no flush', '    flight.sink.flush()?;\n    Ok(()) // no flush'),
        ('R27-post-completion-poll', '    Ok(()) // no flush', '    flight.sink.write(b"probe")?;\n    Ok(()) // no flush'),
        ('R28-copy-after-admission', before, '        let copy=bytes.to_vec();std::hint::black_box(&copy);\n'+before),
        ('R29-alloc-only', '    query_step();', '    let a=Box::new([1u8;128]);std::hint::black_box(&a);\n    query_step();'),
        ('R30-zeroed-only', '    query_step();', '    let a=vec![0u8;128];std::hint::black_box(&a);\n    query_step();'),
        ('R31-realloc-only', '    query_step();', '    let mut a=Vec::<u8>::with_capacity(1);a.reserve(128);std::hint::black_box(&a);\n    query_step();'),
        ('R32-double-charge', '.commit_replacing(charge, 0)', '.commit_replacing(charge+1, 0)'),
        ('R33-refund-retained', '.commit_replacing(charge, 0)', '.commit_replacing(charge, charge)'),
        ('R34-omit-charge', '.commit_replacing(charge, 0)', '.commit_replacing(0, 0)'),
        ('R35-undersized-preflight', 'b.reserve(charge)', 'b.reserve(0)'),
        ('R36-no-live-query-counter', 'QUERIES.with(|n| n.set(n.get() + 1));', 'QUERIES.with(|n| n.set(n.get()));'),
        ('R37-source-prefix-rescan', '    let mut flight = Flight {', '    for p in source.cursor() { std::hint::black_box(p); }\n    let mut flight = Flight {'),
        ('R38-rewrite-checksum', before, '        let rewritten=bytes.iter().map(|b| if *b==b\'0\' { b\'1\' } else {*b}).collect::<Vec<_>>();\n        if bytes.len() <= 1024 {flight.sink.write_all(&rewritten)?;continue;}\n'+before),
        ('R39-normalize-CRLF', before, '        let rewritten=bytes.iter().copied().filter(|b| *b!=13).collect::<Vec<_>>();\n        if bytes.len() <= 1024 {flight.sink.write_all(&rewritten)?;continue;}\n'+before),
    ]
    # No unreachable code/unused-variable warnings: the withholding mutant is
    # a reachable conditional, so it tests refusal instead of failing compilation.
    kernels = [(n,o, '        if !bytes.is_empty() { return Err(ErrorKind::Unsupported.into()); }\n'+before if n=='R15-overwithhold' else v) for n,o,v in kernels]
    for name, old, new in kernels:
        yield name, KERNEL, old, new
    yield 'R46-empty-write', KERNEL, '            continue;\n        }\n        flight.pending = bytes;', '            flight.sink.write(bytes)?;\n            continue;\n        }\n        flight.pending = bytes;'
    yield 'R47-omit-admission-control-charge', KERNEL, "            + size_of::<crate::budget::BudgetReservation<'_>>()", ''
    yield 'R48-open-source', REVISION, '            return Ok(None);', '            return Ok(Some(Revision {producer:self,owner:o,id}));'
    call = '        crate::replay::emit(self, sink, workspace, work)'
    extra = [
        ('R40-other-owner', 'let other=self.producer.revision((self.id+1)%self.producer.owner_count()).unwrap().unwrap();\n        crate::replay::emit(&other,sink,workspace,work)'),
        ('R41-always-owner-zero', 'let other=self.producer.revision(0).unwrap().unwrap();\n        crate::replay::emit(&other,sink,workspace,work)'),
        ('R42-archive-walk', 'for id in 0..self.producer.owner_count(){for pair in self.producer.revision(id).unwrap().unwrap().pairs(){std::hint::black_box(pair);}}\n'+call.strip()),
        ('R43-frame-walk', 'for item in self.items(){std::hint::black_box(item.region());}\n'+call.strip()),
        ('R45-receipt-walk', 'let mut n=0;while let Some(r)=self.receipt(n){std::hint::black_box(r);n+=1;}\n'+call.strip()),
        ('R44-map-walk', 'for item in self.items(){for p in item.map_raw(){std::hint::black_box(p);}}\n'+call.strip()),
    ]
    for name, body in extra:
        if name=='R42-archive-walk':
            body=body.replace('get(&self.producer.owners,id)', 'super::get(&self.producer.owners,id)')
        yield name, ADAPTER, call, '        '+body


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('--output', type=Path, required=True)
    parser.add_argument('--only', help='comma-separated full names')
    parser.add_argument('--timeout', type=int, default=180)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    env = {**os.environ, 'CARGO_BUILD_JOBS':'2'}
    commands = {
        'lib': ['cargo','test','-p','irig106-tmats','--all-features','--lib','replay_'],
        'integration': ['cargo','test','-p','irig106-tmats','--all-features','--test','paged_replay'],
        'doc': ['cargo','test','-p','irig106-tmats','--all-features','--doc'],
    }
    def run(name, scope):
        path = args.output/f'{name}-{scope}.log'
        with path.open('w') as log:
            start=time.monotonic()
            p=subprocess.Popen(commands[scope],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
            timed_out=False
            try:
                code=p.wait(timeout=args.timeout)
            except subprocess.TimeoutExpired:
                # This process group belongs solely to this run, including any
                # test-created rustc/cargo/binary children. Never kill by name.
                os.killpg(p.pid,signal.SIGKILL)
                p.wait()
                code=124;timed_out=True
        text=path.read_text()
        if not timed_out:
            assert 'could not compile' not in text and 'error[E' not in text,(name,scope,'invalid compile',path)
        counts=re.findall(r'test result: .*? (\d+) passed; (\d+) failed;',text)
        assert timed_out or counts and any(int(p)+int(f)>0 for p,f in counts),(name,scope,'empty scope',path)
        return {'exit':code,'results':counts,'timeout':timed_out,'seconds':round(time.monotonic()-start,2)}
    report={'commands':commands,'timeout_seconds':args.timeout,'baseline':{s:run('baseline',s) for s in commands},'mutants':[]}
    assert all(v['exit']==0 for v in report['baseline'].values())
    for name,path,old,new in probes():
        if args.only and name not in args.only.split(','):continue
        original=path.read_bytes()
        text=original.decode()
        assert text.count(old)==1,(name,'unmatched/nonunique edit',text.count(old))
        try:
            path.write_text(text.replace(old,new))
            results={s:run(name,s) for s in commands}
            killed=[s for s,v in results.items() if v['exit']]
            report['mutants'].append({'name':name,'killed':killed,'scopes':results})
            assert killed,(name,'SURVIVED')
            print(name,'KILLED',','.join(killed),flush=True)
        finally:
            path.write_bytes(original)
            (args.output/'report.json').write_text(json.dumps(report,indent=2)+'\n')
    print('All sources restored',flush=True)

if __name__=='__main__':main()
