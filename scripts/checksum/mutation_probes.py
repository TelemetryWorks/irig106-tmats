"""Explicit maintenance run; restores only its own changed sources after EVERY
mutant. No original C is compiled/run here. Three separate Rust test commands
per mutant, with nonzero baseline counts; future kernels remain deferred.
"""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess
from oracle import ROOT

DOMAIN=ROOT/'crates/irig106-tmats/src/checksum_domain.rs'
ADAPTER=ROOT/'crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/revision/checksum.rs'


def probes():
    base=[
      ('D01-ignore-exclusion','let Some(s) = self.omit else','let Some(s) = None::<Span> else'),
      ('D02-exclude-extra-byte','(s.start() + s.len()).min(end)','(s.start() + s.len() + 1).min(end)'),
      ('D03-exclude-one-less','(s.start() + s.len()).min(end)','(s.start() + s.len() - 1).min(end)'),
      ('D04-trim-outside-bytes','return Some((base, bytes));','return Some((base, bytes.trim_ascii()));'),
      ('D05-truncate-nul','return Some((base, bytes));',"return Some((base, bytes.split(|b| *b == 0).next().unwrap()));"),
      ('D06-truncate-high','return Some((base, bytes));',"return Some((base, bytes.split(|b| *b >= 128).next().unwrap()));"),
      ('D07-rewrite-case','return Some((base, bytes));',r'return Some((base, if bytes == b"G\\PN:TEST;" { &b"g\\pn:test;"[..] } else {bytes}));'),
      ('D08-over-withhold','if carrier != Carrier::RawText {','if carrier != Carrier::RawText || omit.is_some() {'),
      ('D13-false-fail','"Unavailable"','"Failed"'),
      ('D14-receiver-unchecked','self.receiver != (self.workspace as *const Workspace<S>).addr()','false'),
      ('D15-source-unchecked','self.identity != self.workspace.source.identity()','false'),
      ('D16-extent-unchecked','self.extent != self.workspace.source.extent()','false'),
      ('D17-bounds-unchecked','Span::new(s.start(), s.len(), extent).is_none()','false'),
      ('D18-empty-exclusion','s.is_empty() ||','false ||'),
      ('D19-source-replay','        Ok(Parts {','        for p in self.workspace.source.cursor() { std::hint::black_box(p); }\n        Ok(Parts {'),
      ('D20-query-alloc','        query_step();\n        if self.done {','        let a=Box::new([1u8;128]);std::hint::black_box(&a);\n        query_step();\n        if self.done {'),
      ('D21-query-zeroed','        query_step();\n        if self.done {','        let a=vec![0u8;128];std::hint::black_box(&a);\n        query_step();\n        if self.done {'),
      ('D22-query-realloc','        query_step();\n        if self.done {','        let mut a=Vec::<u8>::with_capacity(1);a.reserve(128);std::hint::black_box(&a);\n        query_step();\n        if self.done {'),
      ('D23-double-debit','.commit_replacing(charge, 0)','.commit_replacing(charge+1, 0)'),
      ('D24-refund-retained','.commit_replacing(charge, 0)','.commit_replacing(charge, charge)'),
      ('D25-omit-charge','.commit_replacing(charge, 0)','.commit_replacing(0, 0)'),
      ('D26-late-preflight','budget.reserve(charge)','budget.reserve(0)'),
      ('D30-reason-swap','"invalid raw exclusion"','"raw source identity or extent changed"'),
    ]
    for n,carrier in enumerate(['PacketData','SecondaryHeader','Format4','Flex'],9):
        base.append((f'D{n:02}-wrong-{carrier}','if carrier != Carrier::RawText {',f'if carrier != Carrier::RawText && carrier != Carrier::{carrier} {{'))
    out=[(name,DOMAIN,old,new) for name,old,new in base]
    out += [
       ('D27-owner-id-reused',ADAPTER,'            self.id,','            0,'),
       ('D28-producer-unbound',ADAPTER,'(self.producer as *const _ as *const ()).addr()','0'),
       ('D29-owner-unbound',ADAPTER,'(self.owner as *const _ as *const ()).addr()','0'),
    ]
    for name,body in [
       ('D31-other-owner-archive', 'for id in 0..self.producer.owner_count() { if id!=self.id {if let Ok(Some(r))=self.producer.revision(id) {for p in r.cursor() {std::hint::black_box(p);}}}}'),
       ('D32-receipt-archive', 'for n in 0..self.pair_count() { std::hint::black_box(self.receipt(n)); }'),
       ('D33-frame-archive', 'for item in self.items() { std::hint::black_box(item.region()); }'),
       ('D34-map-archive', 'for p in self.pairs() {let n=p.fragment().text_bytes().len(); for m in p.provenance().map_range(crate::Span::new(0,n,n).unwrap()).unwrap() {std::hint::black_box(m);}}'),
    ]:
       out.append((name,ADAPTER,'        self.cursor()',body+'\n        self.cursor()'))
    return out


def oracle_probes():
    source=ROOT/'scripts/checksum/oracle.py'
    faults=[
      ('F01-endian','(8*j)','(8*(1-j))'),
      ('F02-odd-padding','a = sum(words) % 65535','words = [w | (0xff00 if i==len(words)-1 and len(data)%2 else 0) for i,w in enumerate(words)]\n    a = sum(words) % 65535'),
      ('F03-modulus','% 65535','% 65536'),
      ('F04-weight','(len(words)-i)*w','w'),
      ('F05-saturation','sum(values) % (1 << 32)','min(sum(values), (1<<32)-1)'),
      ('F06-whole-document','sum(values) % (1 << 32)',"fletcher(b''.join(selected(p,flags) or b'' for p in lines))"),
      ('F07-deduplication','sum(values) % (1 << 32)','sum(set(values)) % (1<<32)'),
      ('F08-fix-D7',"b'DPOC1', b'DPOC2', b'DPOC3',", "b'DPOC1', b'DPOC2', b'DPOC3', b'DPOC4',"),
      ('F09-filter-neighbor',"b'RI'+str(i).encode() for i in range(1, 11)","b'RI'+str(i).encode() for i in range(1, 12)"),
      ('F10-retain-COM',"if not flags & 3 and code == b'COM':","if False:"),
      ('F11-invert-G','if not flags & 9 and section.startswith', 'if flags & 9 and section.startswith'),
      ('F12-zero-version','((version or 1) & 15)','(version & 15)'),
      ('F13-negative-version','if version > 1:', 'if version > 1 or version < 0:'),
      ('F14-high-flags','((flags & 15) << 4)','(flags << 4)'),
      ('F15-preserve-CRLF','if b not in (10, 13):', 'if True:'),
      ('F16-rewrite-whitespace','line.append(b)','line.append(32 if b==9 else b)'),
      ('F18-nonzero-initialization','a = sum(words) % 65535','a = (sum(words)+1) % 65535'),
      ('F19-host-width-sum','sum(values) % (1 << 32)','sum(values)'),
      ('F17-ignore-NUL',"segment = segment.split(b'\\0', 1)[0]","segment = segment.replace(b'\\0',b'')"),
    ]
    return [(name,source,old,new) for name,old,new in faults]


def main():
    ap=argparse.ArgumentParser()
    ap.add_argument('--output',type=Path,required=True)
    ap.add_argument('--only')
    ap.add_argument('--oracles',action='store_true')
    a=ap.parse_args();a.output.mkdir(parents=True,exist_ok=True)
    commands={
      'lib':['cargo','test','-p','irig106-tmats','--lib','checksum_'],
      'integration':['cargo','test','-p','irig106-tmats','--test','checksum_domain'],
      'doc':['cargo','test','-p','irig106-tmats','--doc'],
    }
    if a.oracles:
        commands['python']=['python3','-m','unittest','discover','-s','scripts/checksum','-p','test_*.py','-v']
    env={**os.environ,'CARGO_BUILD_JOBS':'2'}
    def run(name,scope):
        with (a.output/f'{name}-{scope}.log').open('w') as log:
            result=subprocess.run(commands[scope],cwd=ROOT,env=env,stdout=log,stderr=subprocess.STDOUT,timeout=240)
        text=(a.output/f'{name}-{scope}.log').read_text()
        assert 'could not compile' not in text and 'error[E' not in text,(name,scope,'invalid mutant or compile failure')
        if scope=='python':
            count=re.search(r'Ran (\d+) tests',text)
            assert count and int(count[1])>0,(name,'empty Python scope')
            return {'exit':result.returncode,'tests':int(count[1])}
        counts=re.findall(r'test result: .*? (\d+) passed; (\d+) failed;',text)
        assert counts and any(int(p)+int(f)>0 for p,f in counts),(name,scope,'empty scope')
        return {'exit':result.returncode,'results':counts}
    report={'commands':commands,'baseline':{s:run('baseline',s) for s in commands},'mutants':[]}
    assert all(v['exit']==0 for v in report['baseline'].values())
    for name,path,old,new in (oracle_probes() if a.oracles else probes()):
        if a.only and name not in a.only.split(','):continue
        original=path.read_bytes();text=original.decode()
        assert old in text,(name,'unmatched edit')
        try:
            path.write_text(text.replace(old,new))
            result={s:run(name,s) for s in commands}
            killed=[s for s,v in result.items() if v['exit']]
            assert killed,(name,'SURVIVED')
            report['mutants'].append({'name':name,'killed':killed,'scopes':result})
            print(name,'KILLED',','.join(killed),flush=True)
        finally:
            path.write_bytes(original)
            (a.output/'report.json').write_text(json.dumps(report,indent=2)+'\n')
    print('All completed sources restored',flush=True)


if __name__=='__main__': main()
