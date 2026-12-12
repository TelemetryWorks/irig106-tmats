"""Finite measurement executor. Default is cheap preflight; timings require GitHub main push."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import resource
import shutil
import signal
import statistics
import subprocess
import time
import inventory
import fixtures
from policy import gate as policy_gate, PolicyFailure, InvalidInstrumentation

ROOT=inventory.ROOT
HERE=Path(__file__).resolve().parent

def cells():
    wires=[('single',n) for n in (2,128,8192)]+[('interleaved',n) for n in (2,64,4096)]+[('q',4097)]
    ingest=[f'document:{mode}:{n}' for mode in ('copy','admit') for n in (4096,262144,4194304)]
    ingest += [f'flat:single:{n}' for n in (2,128,8192)]
    ingest += [f'host:{kind}:{n}' for kind,n in wires]
    ingest += [f'core:{kind}:{n}' for kind,n in wires]
    views=[f'view:document:admit:{n}' for n in (4096,262144,4194304)]+[f'view:flat:single:{n}' for n in (2,128,8192)]+[f'view:host:{kind}:{n}' for kind,n in wires]
    return ingest+views

def child(cmd,timeout,log,env=None,limit=False):
    def limits():
        resource.setrlimit(resource.RLIMIT_AS,(2<<30,2<<30))
        resource.setrlimit(resource.RLIMIT_CORE,(0,0))
    with log.open('w') as stream:
        p=subprocess.Popen(cmd,cwd=ROOT,env=env,stdout=stream,stderr=subprocess.STDOUT,start_new_session=True,preexec_fn=limits if limit else None)
        try: return p.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            os.killpg(p.pid,signal.SIGKILL);p.wait();return 124

def build(out,release):
    original_inventory=inventory.check()
    build_deadline=time.monotonic()+600
    dest=out/'probe';dest.mkdir(parents=True,exist_ok=True)
    shutil.copytree(ROOT/'crates/irig106-tmats/src',dest/'src',dirs_exist_ok=True)
    shutil.copytree(ROOT/'crates/irig106-tmats/tests/data',dest/'tests/data',dirs_exist_ok=True)
    shutil.copy(ROOT/'Cargo.lock',dest/'Cargo.lock')
    gate=dest/'gate';gate.mkdir(exist_ok=True);shutil.copy(HERE/'gate.rs',gate/'lib.rs')
    (gate/'Cargo.toml').write_text('[package]\nname="measure-gate"\nversion="0.0.0"\nedition="2024"\n[lib]\npath="lib.rs"\n')
    manifest='''[package]
name="tmats-measure-probe"
version="0.1.0"
edition="2024"
autotests=false
[workspace]
[features]
default=["std"]
std=["irig106-types/std"]
[dependencies]
irig106-core="=0.3.0"
irig106-types={version="=0.2.0",default-features=false}
measure-gate={path="gate"}
[profile.release]
opt-level=3
codegen-units=1
lto=true
panic="unwind"
debug-assertions=false
overflow-checks=false
'''
    if '[profile.release]\nlto = true\ncodegen-units = 1' not in (ROOT/'Cargo.toml').read_text(): raise ValueError('release profile requires review')
    (dest/'Cargo.toml').write_text(manifest)
    changes={}
    def rewrite(path,fn):
        p=dest/'src'/path;before=p.read_text();after=fn(before);p.write_text(after);changes[path]=dict(original=hashlib.sha256(before.encode()).hexdigest(),copied=hashlib.sha256(after.encode()).hexdigest())
    def copy_hook(s,needle,hook):
        assert s.count(needle)==1
        return s.replace(needle,needle+'\nmeasure_gate::copy('+hook+');')
    rewrite('document.rs',lambda s:copy_hook(s,'owned.extend_from_slice(source);','0, source.len()')+'\npub(crate) fn measurement_slack(d:&mut TmatsDocument)->Result<(),std::collections::TryReserveError>{d.source.try_reserve_exact(64)}\n')
    rewrite('owned_setup.rs',lambda s:copy_hook(s,'text.extend_from_slice(piece);','1, piece.len()'))
    # Disable test-only visit counters for timing, SAME build for paired pass.
    import re
    events=['input','pages','catalog','freeze_steps','committed','freeze_written','assessment_check','assessment_steps','assessment_written','assessment_byte']
    def toggle(s):
        for name in events:
            pattern=r'(pub\(crate\) fn '+name+r'\([^)]*\)\s*\{)'
            s,n=re.subn(pattern,r'\1\nif !measure_gate::enabled() { return; }',s)
            assert n==1,name
        return s
    rewrite('work_counter.rs',toggle)
    rewrite('setup_sequence/mapped/phase/paged/host.rs',lambda s:s+'\n'+(HERE/'host_probe.rs').read_text())
    rewrite('setup_sequence/mapped/public.rs',lambda s:s+'\n'+(HERE/'flat_probe.rs').read_text())
    shutil.copy(HERE/'probe.rs',dest/'src/measurement.rs')
    rewrite('lib.rs',lambda s:s+'\n#[cfg(test)] mod measurement;\n')
    (out/'probe-deltas.json').write_text(json.dumps(changes,indent=2)+'\n')
    (out/'effective-profile.json').write_text(json.dumps(dict(opt_level=3,codegen_units=1,lto='fat',panic='unwind',debug_assertions=False,overflow_checks=False,features=['std'],overhead='cfg(test), disabled-but-compiled hooks and allocator wrapper; NOT production-binary latency',ambient={k:os.environ.get(k) for k in ('RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','RUSTC_WRAPPER')}),indent=2)+'\n')
    if any(os.environ.get(k) for k in ('RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','RUSTC_WRAPPER')):raise ValueError('ambient compiler override')
    cmd=['cargo','test','--manifest-path',str(dest/'Cargo.toml'),'--lib','--no-run','-j2','-vv']
    if release:cmd.append('--release')
    status=child(cmd,max(1,build_deadline-time.monotonic()),out/'build.log')
    if status:raise RuntimeError(f'build incomplete ({status}); see build.log')
    # Cargo test executable name is content-addressed; no invocation of Cargo in cell.
    mode='release' if release else 'debug'
    exes=[p for p in (dest/'target'/mode).rglob('tmats_measure_probe-*') if p.is_file() and os.access(p,os.X_OK) and p.suffix=='']
    assert len(exes)==1,exes
    # Bind final copied closure/deltas before execution; detect postbuild edits.
    copied={str(p.relative_to(dest)):hashlib.sha256(p.read_bytes()).hexdigest() for p in dest.rglob('*.rs') if 'target' not in p.parts}
    (out/'copied-source.json').write_text(json.dumps(copied,indent=2)+'\n')
    if inventory.check()!=original_inventory:raise ValueError('source inventory changed during build')
    status=child(['cargo','test','--manifest-path',str(gate/'Cargo.toml'),'--target-dir',str(dest/'target'),'-j2'],max(1,build_deadline-time.monotonic()),out/'allocator-controls.log')
    if status:raise ValueError('allocator positive control failed')
    # Real runtime-counter sensitivity AFTER a valid source inventory, not merely
    # a hash mismatch. Separate child per fault; no timing samples.
    controls=[]
    status=child([str(exes[0]),'measurement::refusal_controls','--exact','--nocapture','--test-threads=1'],max(1,min(60,build_deadline-time.monotonic())),out/'refusal-controls.log',limit=True)
    if status:raise ValueError('refusal/copy-per-attempt control failed')
    # Existing signed-policy variants are untimed controls, not extra timed cells.
    # Fresh processes start with visit counters enabled and allocator collection off.
    regression_names=[
        'setup_sequence::mapped::phase::paged::tests::retirement_append_reports_the_distinct_retired_summary_recipient_before_handoff',
        'setup_sequence::mapped::phase::paged::tests::retirement_positioned_core_refusal_preserves_all_memberships_and_summaries',
        'setup_sequence::mapped::phase::paged::host::tests::public_delivery_and_views_match_an_independent_private_producer_on_real_traces',
    ]
    for i,name in enumerate(regression_names):
        log=out/f'variant-{i}.log'
        code=child([str(exes[0]),name,'--exact','--nocapture','--test-threads=1'],max(1,min(120,build_deadline-time.monotonic())),log,limit=True)
        if code or '1 passed' not in log.read_text():raise ValueError(f'untimed signed-policy control {name} did not pass')
    for fault in range(1,5):
        log=out/f'counter-fault-{fault}.log'
        env={**os.environ,'MEASURE_CELL':'document:admit:4096','MEASURE_TIMING':'0','MEASURE_FAULT':str(fault)}
        code=child([str(exes[0]),'measurement::cell','--exact','--ignored','--nocapture','--test-threads=1'],max(1,min(60,build_deadline-time.monotonic())),log,env,limit=True)
        if code in (0,124) or 'PolicyFailure:' not in log.read_text():raise ValueError(f'runtime copy fault {fault} not killed')
        controls.append(dict(fault=fault,outcome='Killed',exit=code))
    (out/'counter-controls.json').write_text(json.dumps(controls,indent=2)+'\n')
    return exes[0],dest,copied

def main():
    p=argparse.ArgumentParser(__doc__);p.add_argument('--output',type=Path,required=True);p.add_argument('--timings',action='store_true');p.add_argument('--smoke',action='store_true');args=p.parse_args()
    if args.timings and not (os.environ.get('GITHUB_ACTIONS')=='true' and os.environ.get('GITHUB_EVENT_NAME')=='push' and os.environ.get('GITHUB_REF')=='refs/heads/main'):p.error('timings only on GitHub main pushes')
    out=args.output.resolve();out.mkdir(parents=True,exist_ok=True)
    inventory.check()
    if fixtures.manifest(cells()) != json.loads((HERE/'matrix.json').read_text()):raise ValueError('fixture manifest drift')
    if not(args.timings or args.smoke):return
    result=dict(outcome='Incomplete',cells=[],source=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),parents=subprocess.check_output(['git','show','-s','--format=%P','HEAD'],text=True).strip(),run_id=os.environ.get('GITHUB_RUN_ID'),attempt=os.environ.get('GITHUB_RUN_ATTEMPT'),image={k:os.environ.get(k) for k in ('ImageOS','ImageVersion','RUNNER_OS','RUNNER_ARCH')},reference='idmptmat NotRun')
    try:
        result['tools']={cmd[0]:subprocess.check_output(cmd,text=True) for cmd in (['rustc','-Vv'],['cargo','-V'],['uname','-a'])}
        result['run_url']='https://github.com/'+os.environ.get('GITHUB_REPOSITORY','TelemetryWorks/irig106-tmats')+'/actions/runs/'+os.environ.get('GITHUB_RUN_ID','not-run')
        exe,dest,copied=build(out,args.timings)
        for path,digest in copied.items():
            if hashlib.sha256((dest/path).read_bytes()).hexdigest()!=digest:raise ValueError('copied source drift')
        start=time.monotonic()
        names=cells() if args.timings else ['document:admit:4096','view:document:admit:4096','host:single:2','view:host:single:2','flat:single:2','view:flat:single:2','core:single:2','host:interleaved:2','host:q:9','view:host:q:9']
        for i,name in enumerate(names):
            if time.monotonic()-start>=900:break
            cell_start=time.monotonic()
            path=out/f'cell-{i:02}';path.mkdir(exist_ok=True)
            env={**os.environ,'MEASURE_CELL':name,'MEASURE_TIMING':'1' if args.timings else '0','MEASURE_OUTPUT':str(path)}
            code=child([str(exe),'measurement::cell','--exact','--ignored','--nocapture','--test-threads=1'],min(300,max(1,900-(time.monotonic()-start))),path/'cell.log',env,limit=True)
            log_text=(path/'cell.log').read_text()
            witnessed=any(k in log_text for k in ('PolicyFailure:','Host steady nonsetup Q9','raw D1','page D1','catalog D1','independent freeze count','independent changed-fact'))
            outcome='Complete' if code==0 else 'PolicyFailure' if code==101 and witnessed else 'Incomplete'
            row=dict(name=name,outcome=outcome,exit=code)
            if 'InvalidInstrumentation:' in log_text:row['outcome']='InvalidInstrumentation'
            row['teardown']=[l.split('\t')[1:] for l in log_text.splitlines() if l.startswith('TEARDOWN\t')]
            row['fixtures']={p.name:dict(sha256=hashlib.sha256(p.read_bytes()).hexdigest(),bytes=p.stat().st_size) for p in path.glob('*.bin')}
            lines=[line[line.index('MEASURE\t'):].split('\t') for line in (path/'cell.log').read_text().splitlines() if 'MEASURE\t' in line]
            row['observations']=lines
            row['steady_max']=[list(map(int,l.split('\t')[1:])) for l in log_text.splitlines() if l.startswith('STEADY\t')]
            row['work']=[l.split('\t')[1:] for l in log_text.splitlines() if l.startswith('WORK\t')]
            if code==0 and ':document:' not in ':'+name:
                parts=name.split(':');off=int(parts[0]=='view');wire,text,info=fixtures.literal(parts[off+1],int(parts[off+2]))
                if (path/'wire.bin').read_bytes()!=wire or (path/'oracle.bin').read_bytes()!=text:
                    row.update(outcome='PolicyFailure',error='independent literal wire/text oracle mismatch')
            row['qualification']='instrumented cfg(test) probe, NOT production-binary latency'

            if code==0:
                parts=name.split(':');view=parts[0]=='view';off=int(view);route=parts[off]
                n=int(parts[-1]);text_size=n if route=='document' else len(fixtures.literal(parts[off+1],n)[1])
                for observation in (l for l in lines if l[-1]=='true'):
                    counts=list(map(int,observation[4:7]));copies=list(map(int,observation[11:15]))
                    expected_copies=[0,0,0,0] if view or route=='core' else [n,0,0,0] if route=='document' else [0,text_size,0,0]
                    check=dict(family='view' if view else route,steady=False,outcome='Complete',oracle=True,ledger=True,q22=True,d1=True,allocations=counts,copies=copies,expected_copies=expected_copies)
                    policy_gate(check)
                    if route=='host' and not view:
                        if len(row['steady_max'])!=len(lines):raise ValueError('missing steady windows')
                        policy_gate(dict(check,steady=True,allocations=row['steady_max'][-1]))
                expected=8 if args.timings else 1
                if len(lines)!=expected:raise ValueError('missing observations')
                if args.timings:
                    ns=[int(a[3]) for a in lines[2:7]]
                    row['nanoseconds']=dict(raw=ns,min=min(ns),median=statistics.median(ns),max=max(ns))
                    data=json.loads((HERE/'matrix.json').read_text())[name]
                    row['dimensions']=data
                    row['rates']={basis:dict(MiB_per_second=(data[basis]/(1<<20))/(statistics.median(ns)/1e9),decimal_Mbit_per_second=(data[basis]*8/1e6)/(statistics.median(ns)/1e9)) for basis in ('wire_bytes','text_bytes') if data[basis] and min(ns)>0}
                    row['timing']='ReportOnly' if min(ns)>0 else 'ResolutionLimited'
                    if not min(ns):row['outcome']='Incomplete'
            if time.monotonic()-cell_start>300:row['outcome']='Incomplete'
            result['cells'].append(row)
            if row['outcome']!='Complete':break
        for name in names[len(result['cells']):]:result['cells'].append(dict(name=name,outcome='NotRun'))
        outcomes={r['outcome'] for r in result['cells']}
        result['outcome']='Complete' if outcomes=={'Complete'} else 'InvalidInstrumentation' if 'InvalidInstrumentation' in outcomes else 'PolicyFailure' if 'PolicyFailure' in outcomes else 'Incomplete'
    except PolicyFailure as e:result.update(outcome="PolicyFailure",error=str(e))
    except (ValueError,InvalidInstrumentation) as e:result.update(outcome='InvalidInstrumentation',error=str(e))
    except (RuntimeError,OSError,AssertionError) as e:result.update(outcome='Incomplete',error=str(e))
    shutil.rmtree(out/'probe/target',ignore_errors=True)
    (out/'report.json').write_text(json.dumps(result,indent=2)+'\n')
    return {'Complete':0,'PolicyFailure':1,'Incomplete':2,'InvalidInstrumentation':3}[result['outcome']]

if __name__=='__main__':raise SystemExit(main())
