"""Focused #291 review probes, with source restoration and bounded child groups.
C05 temporarily exposes an O(1) current-slot read INSIDE the real History module,
so its refusal cannot be killed merely by formatting/allocation/radix counters.
The accessor and defect are BOTH removed byte-for-byte after every invocation.
"""
import argparse
import json
import os
from pathlib import Path
import re
import signal
import subprocess
import time
from mutation_probes import ROOT, KERNEL, ADAPTER

HISTORY = ADAPTER.parent.parent / 'assessment.rs'


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--output',type=Path,required=True)
    args=parser.parse_args();args.output.mkdir(parents=True,exist_ok=True)
    commands={
        'lib':['cargo','test','-p','irig106-tmats','--all-features','--lib','replay_'],
        'integration':['cargo','test','-p','irig106-tmats','--all-features','--test','paged_replay'],
        'doc':['cargo','test','-p','irig106-tmats','--all-features','--doc'],
    }
    env={**os.environ,'CARGO_BUILD_JOBS':'2'}
    def run(name,scope,command):
        log=args.output/f'{name}-{scope}.log';start=time.monotonic()
        with log.open('w') as output:
            p=subprocess.Popen(command,cwd=ROOT,env=env,stdout=output,stderr=subprocess.STDOUT,start_new_session=True)
            try:code=p.wait(timeout=180)
            except BaseException:
                os.killpg(p.pid,signal.SIGKILL);p.wait();raise
        text=log.read_text()
        assert 'could not compile' not in text and 'error[E' not in text,(name,scope,'compile failure')
        counts=re.findall(r'test result: .*? (\d+) passed; (\d+) failed;',text)
        assert counts and any(int(a)+int(b)>0 for a,b in counts),(name,scope,'empty')
        return {'exit':code,'results':counts,'seconds':round(time.monotonic()-start,2)}
    report={'commands':commands,'timeout_seconds':180,'baseline':{s:run('baseline',s,c) for s,c in commands.items()},'mutants':[]}
    assert all(v['exit']==0 for v in report['baseline'].values())
    for name in ['M03-whole-chunk-oversize','C05-constant-time-ambiguous-refusal','M13-one-interrupted-retry']:
        paths=[KERNEL,ADAPTER,HISTORY];original={p:p.read_bytes() for p in paths}
        try:
            if name.startswith('M03'):
                old='if n > flight.pending.len() {';new='if n > bytes.len() {'
                assert KERNEL.read_text().count(old)==1
                KERNEL.write_text(KERNEL.read_text().replace(old,new))
            elif name.startswith('C05'):
                HISTORY.write_text(HISTORY.read_text()+'''\nimpl History {
    pub(super) fn review_current_structural_split(&self)->bool {
        self.count.checked_sub(1).and_then(|i|self.slots.get(i)).and_then(Option::as_ref).is_some_and(|s|s.structural_split)
    }
}\n''')
                old='        crate::replay::emit(self, sink, workspace, work)'
                new='        if self.owner.assessments.review_current_structural_split() { return Err(std::io::ErrorKind::Unsupported.into()); }\n'+old
                assert ADAPTER.read_text().count(old)==1
                ADAPTER.write_text(ADAPTER.read_text().replace(old,new))
            else:
                old='let n = flight.sink.write(flight.pending)?;'
                new='let n = match flight.sink.write(flight.pending) { Err(e) if e.kind()==ErrorKind::Interrupted => flight.sink.write(flight.pending)?, other=>other? };'
                assert KERNEL.read_text().count(old)==1
                KERNEL.write_text(KERNEL.read_text().replace(old,new))
            results={s:run(name,s,c) for s,c in commands.items()}
            assert results['lib']['exit']!=0,(name,'survived lib')
            if name.startswith('M03'):
                assert results['integration']['exit']!=0
                specific='replay_oversized_progress_after_short_accept_refuses_without_indexing'
            elif name.startswith('C05'):
                assert results['lib']['results']==[('10','1')],results['lib']
                specific='paged_replay_structurally_ambiguous_owner_keeps_exact_bytes_and_assessment'
            else:specific='replay_errors_keep_exact_prefix_stop_once_and_never_probe_after_completion'
            selected=run(name,'selected-lib',commands['lib'][:-1]+[specific])
            assert selected['exit']!=0 and selected['results']==[('0','1')],(name,selected)
            report['mutants'].append({'name':name,'scopes':results,'independent_single_test_kill':{'test':specific,**selected}})
            print(name,'KILLED',','.join(s for s,v in results.items() if v['exit']),'; independent test KILLED',flush=True)
        finally:
            for p,b in original.items():p.write_bytes(b)
            assert all(p.read_bytes()==b for p,b in original.items())
            (args.output/'report.json').write_text(json.dumps(report,indent=2)+'\n')
    print('All three production files restored byte-for-byte',flush=True)

if __name__=='__main__':main()
