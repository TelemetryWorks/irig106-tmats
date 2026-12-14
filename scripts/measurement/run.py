"""Finite measurement executor. Default is cheap preflight; timings require explicit GitHub workflow_dispatch."""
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

def validate_environment(env):
    if any(k.startswith('CARGO_PROFILE_') or (k.startswith('CARGO_TARGET_') and k.endswith('_RUSTFLAGS')) for k in env):
        raise ValueError('ambient profile override')
    if any(env.get(k) for k in ('RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','RUSTC_WRAPPER','RUSTC_WORKSPACE_WRAPPER')):
        raise ValueError('ambient compiler override')

def observations(lines,name,timings):
    expected=8 if timings else 1
    if len(lines)!=expected:raise RuntimeError('missing observations')
    for i,line in enumerate(lines):
        if len(line)!=17 or line[0]!='MEASURE' or line[1]!=name or line[2]!=str(i):raise ValueError('observation identity/extent')
        if line[-1]!=str(not timings or i==7).lower():raise ValueError('paired mode mismatch')
        if any(int(x)<0 for x in line[3:16]):raise ValueError('negative counter')
        if (not timings or i not in range(2,7)) and int(line[3])!=0:raise ValueError('untimed sample mislabelled')

def release_flags(log):
    import re,shlex
    lines=[re.sub(r'\x1b\[[0-9;]*m','',l) for l in log.splitlines() if '--crate-name tmats_measure_probe ' in l]
    if len(lines)!=1:raise ValueError('missing verbose probe compiler identity')
    command=lines[0].split('Running `',1)[-1].rsplit('`',1)[0]
    args=shlex.split(command)
    flags={}
    for i,arg in enumerate(args[:-1]):
        if arg=='-C':
            key,_,value=args[i+1].partition('=');flags[key]=value or True
    if flags.get('opt-level')!='3' or flags.get('codegen-units')!='1' or flags.get('lto') not in (True,'fat'):
        raise ValueError('actual release compiler profile mismatch')
    for name in ('debug-assertions','overflow-checks'):
        if flags.get(name,'off') not in ('off','false','no'):raise ValueError('actual '+name+' mismatch')
    if flags.get('panic','unwind')!='unwind':raise ValueError('actual panic profile mismatch')
    return dict(command=command,codegen=flags,effective_defaults=dict(panic='unwind',debug_assertions=False,overflow_checks=False))

def checked_replace(source, needle, replacement, expected=1):
    if source.count(needle) != expected:
        raise InvalidInstrumentation(f'copy/hook needle mismatch: {needle!r}')
    return source.replace(needle, replacement)


def child_outcome(code, text, assertion_control=False):
    if code == 124 or code < 0:
        return 'Incomplete'
    if 'InvalidInstrumentation:' in text:
        return 'InvalidInstrumentation'
    if code == 101 and ('PolicyFailure:' in text or
                        (assertion_control and 'test result: FAILED' in text)):
        return 'PolicyFailure'
    return 'Complete' if code == 0 else 'Incomplete'


def require_control(code, log, name):
    text=log.read_text()
    outcome=child_outcome(code,text,assertion_control=True)
    if outcome=='PolicyFailure':raise PolicyFailure(f'{name} failed; see {log.name}')
    if outcome=='InvalidInstrumentation':raise InvalidInstrumentation(f'{name}: see {log.name}')
    if outcome!='Complete' or '1 passed' not in text:
        raise RuntimeError(f'{name} incomplete; see {log.name}')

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
        return checked_replace(s,needle,needle+'\nmeasure_gate::copy('+hook+');')
    rewrite('document.rs',lambda s:copy_hook(s,'owned.extend_from_slice(source);','0, source.len()')+'\npub(crate) fn measurement_slack(d:&mut TmatsDocument)->Result<(),std::collections::TryReserveError>{d.source.try_reserve_exact(64)}\n')
    rewrite('owned_setup.rs',lambda s:copy_hook(s,'text.extend_from_slice(piece);','1, piece.len()'))
    # Disable test-only visit counters for timing, SAME build for paired pass.
    import re
    events=['input','pages','catalog','freeze_steps','committed','freeze_written','assessment_check','assessment_steps','assessment_written','assessment_byte']
    def toggle(s):
        for name in events:
            pattern=r'(pub\(crate\) fn '+name+r'\([^)]*\)\s*\{)'
            s,n=re.subn(pattern,r'\1\nif !measure_gate::enabled() { return; }',s)
            if n!=1:raise InvalidInstrumentation('counter hook mismatch: '+name)
        return s
    rewrite('work_counter.rs',toggle)
    def host_hooks(s):
        for call in ('self.inner.dispatch(r, b, w)','self.inner.terminal(o, b, w)'):
            s=checked_replace(s,call,'{ let result='+call+'; measure_gate::phase(w.targets+w.roles+w.validations+w.captures+w.publications); result }',expected=2 if 'dispatch' in call else 1)
        return s+'\n'+(HERE/'host_probe.rs').read_text()
    rewrite('setup_sequence/mapped/phase/paged/host.rs',host_hooks)
    rewrite('setup_sequence/mapped/public.rs',lambda s:s+'\n'+(HERE/'flat_probe.rs').read_text())
    shutil.copy(HERE/'probe.rs',dest/'src/measurement.rs')
    rewrite('lib.rs',lambda s:s+'\n#[cfg(test)] mod measurement;\n')
    (out/'probe-deltas.json').write_text(json.dumps(changes,indent=2)+'\n')
    (out/'effective-profile.json').write_text(json.dumps(dict(opt_level=3,codegen_units=1,lto='fat',panic='unwind',debug_assertions=False,overflow_checks=False,features=['std'],overhead='cfg(test), disabled-but-compiled hooks and allocator wrapper; NOT production-binary latency',ambient={k:os.environ.get(k) for k in ('RUSTFLAGS','CARGO_ENCODED_RUSTFLAGS','RUSTC_WRAPPER','RUSTC_WORKSPACE_WRAPPER')}),indent=2)+'\n')
    validate_environment(os.environ)
    cmd=['cargo','+1.100.1','test','--manifest-path',str(dest/'Cargo.toml'),'--lib','--no-run','-j2','-vv']
    if release:cmd.append('--release')
    status=child(cmd,max(1,build_deadline-time.monotonic()),out/'build.log')
    if status:raise RuntimeError(f'build incomplete ({status}); see build.log')
    if release:(out/'actual-release-flags.json').write_text(json.dumps(release_flags((out/'build.log').read_text()),indent=2)+'\n')
    # Cargo test executable name is content-addressed; no invocation of Cargo in cell.
    mode='release' if release else 'debug'
    exes=[p for p in (dest/'target'/mode).rglob('tmats_measure_probe-*') if p.is_file() and os.access(p,os.X_OK) and p.suffix=='']
    if len(exes)!=1:raise RuntimeError('missing/unexpected compiler executable output')
    # Bind final copied closure/deltas before execution; detect postbuild edits.
    copied={str(p.relative_to(dest)):hashlib.sha256(p.read_bytes()).hexdigest() for p in dest.rglob('*.rs') if 'target' not in p.parts}
    (out/'copied-source.json').write_text(json.dumps(copied,indent=2)+'\n')
    if inventory.check()!=original_inventory:raise ValueError('source inventory changed during build')
    status=child(['cargo','+1.100.1','test','--manifest-path',str(gate/'Cargo.toml'),'--target-dir',str(dest/'target'),'-j2'],max(1,build_deadline-time.monotonic()),out/'allocator-controls.log')
    if status==124 or status<0:raise RuntimeError('allocator positive control incomplete')
    if status:raise InvalidInstrumentation('allocator positive control failed')
    # Real runtime-counter sensitivity AFTER a valid source inventory, not merely
    # a hash mismatch. Separate child per fault; no timing samples.
    controls=[]
    status=child([str(exes[0]),'measurement::refusal_controls','--exact','--nocapture','--test-threads=1'],max(1,min(60,build_deadline-time.monotonic())),out/'refusal-controls.log',limit=True)
    require_control(status,out/'refusal-controls.log','refusal/copy-per-attempt control')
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
        require_control(code,log,'signed-policy '+name)
    for fault in range(1,5):
        log=out/f'counter-fault-{fault}.log'
        env={**os.environ,'MEASURE_CELL':'document:admit:4096','MEASURE_TIMING':'0','MEASURE_FAULT':str(fault)}
        code=child([str(exes[0]),'measurement::cell','--exact','--ignored','--nocapture','--test-threads=1'],max(1,min(60,build_deadline-time.monotonic())),log,env,limit=True)
        if code in (0,124) or 'PolicyFailure:' not in log.read_text():raise ValueError(f'runtime copy fault {fault} not killed')
        controls.append(dict(fault=fault,outcome='Killed',exit=code))
    # MH: a plain assert!, not a hand-selected message substring, is policy.
    log=out/'plain-assert-control.log'
    code=child([str(exes[0]),'measurement::plain_assert_policy_control','--exact','--ignored','--nocapture','--test-threads=1'],60,log,limit=True)
    outcome=child_outcome(code,log.read_text())
    if outcome!='PolicyFailure':raise InvalidInstrumentation('plain assertion classifier control survived')
    controls.append(dict(fault='MH plain assert',outcome=outcome,exit=code))
    log=out/'unmarked-variant-control.log'
    code=child([str(exes[0]),'measurement::unmarked_variant_policy_control','--exact','--ignored','--nocapture','--test-threads=1'],60,log,limit=True)
    try:require_control(code,log,'unmarked ME/MG regression')
    except PolicyFailure:controls.append(dict(fault='unmarked signed-policy assertion',outcome='PolicyFailure',exit=code))
    else:raise InvalidInstrumentation('signed-policy failure was not PolicyFailure')
    log=out/'library-error-control.log'
    code=child([str(exes[0]),'measurement::library_error_policy_control','--exact','--ignored','--nocapture','--test-threads=1'],60,log,limit=True)
    outcome=child_outcome(code,log.read_text())
    if outcome!='PolicyFailure':raise InvalidInstrumentation('library Err classifier control survived')
    controls.append(dict(fault='expected library result is Err',outcome=outcome,exit=code))
    for name,env,expected in (
        ('measurement::observer_window_control',os.environ.copy(),'Complete'),
        ('measurement::observer_window_control',{**os.environ,'MEASURE_FAULT':'5'},'InvalidInstrumentation'),
        ('measurement::cell',{**os.environ,'MEASURE_CELL':'host:single:2','MEASURE_TIMING':'0','MEASURE_FAULT':'5'},'InvalidInstrumentation'),
    ):
        log=out/f'observer-control-{len(controls)}.log'
        args=[str(exes[0]),name,'--exact','--nocapture','--test-threads=1']
        if name.endswith('::cell'):args.append('--ignored')
        code=child(args,60,log,env,limit=True)
        outcome=child_outcome(code,log.read_text())
        if outcome!=expected:raise InvalidInstrumentation('runtime observer classification control failed')
        if outcome=='Complete' and '1 passed' not in log.read_text():raise RuntimeError('missing observer control output')
        controls.append(dict(fault=name+':'+env.get('MEASURE_FAULT','none'),outcome=outcome,exit=code))
    (out/'counter-controls.json').write_text(json.dumps(controls,indent=2)+'\n')
    return exes[0],dest,copied

def timing_allowed(env):
    return env.get('GITHUB_ACTIONS') == 'true' and env.get('GITHUB_EVENT_NAME') == 'workflow_dispatch'


def accepted_baseline(timings, outcome, names, env):
    return timings and outcome == 'Complete' and names == cells() and env.get('GITHUB_REF') == 'refs/heads/main'


def main():
    p=argparse.ArgumentParser(__doc__);p.add_argument('--output',type=Path,required=True);p.add_argument('--timings',action='store_true');p.add_argument('--smoke',action='store_true');args=p.parse_args()
    if args.timings and not timing_allowed(os.environ):p.error('timings only on explicit GitHub workflow_dispatch')
    out=args.output.resolve();out.mkdir(parents=True,exist_ok=True)
    inventory.check()
    if fixtures.manifest(cells()) != json.loads((HERE/'matrix.json').read_text()):raise ValueError('fixture manifest drift')
    if not(args.timings or args.smoke):return
    result=dict(mode='releaseMeasurement' if args.timings else 'untimedControls',accepted_baseline=False,outcome='Incomplete',cells=[],source=subprocess.check_output(['git','rev-parse','HEAD'],text=True).strip(),ref=os.environ.get('GITHUB_REF'),ref_name=os.environ.get('GITHUB_REF_NAME'),parents=subprocess.check_output(['git','show','-s','--format=%P','HEAD'],text=True).strip(),run_id=os.environ.get('GITHUB_RUN_ID'),attempt=os.environ.get('GITHUB_RUN_ATTEMPT'),image={k:os.environ.get(k) for k in ('ImageOS','ImageVersion','RUNNER_OS','RUNNER_ARCH')},reference='idmptmat NotRun',policy=dict(core_reader='seek_checked immutable synthetic StableSource',whole_policy='WholePolicy::new()',verify_DATA=True,stream_opt_in=False,layout='V24R1 explicit premise',budget_limit=512<<20))
    try:
        if not result['parents']:raise RuntimeError('checkout parents missing; require fetch-depth 2')
        result['tools']={cmd[0]:subprocess.check_output(cmd,text=True) for cmd in (['rustc','+1.100.1','-Vv'],['cargo','+1.100.1','-V'],['uname','-a'])}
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
            row=dict(name=name,outcome=child_outcome(code,log_text),exit=code)
            row['inventories']=[l[l.index('INVENTORY\t'):].split('\t')[1:] for l in log_text.splitlines() if 'INVENTORY\t' in l]
            row['teardown']=[l[l.index('TEARDOWN\t'):].split('\t')[1:] for l in log_text.splitlines() if 'TEARDOWN\t' in l]
            row['fixtures']={p.name:dict(sha256=hashlib.sha256(p.read_bytes()).hexdigest(),bytes=p.stat().st_size) for p in path.glob('*.bin')}
            lines=[line[line.index('MEASURE\t'):].split('\t') for line in (path/'cell.log').read_text().splitlines() if 'MEASURE\t' in line]
            row['observations']=lines
            row['steady_max']=[list(map(int,l.split('\t')[1:])) for l in log_text.splitlines() if l.startswith('STEADY\t')]
            row['core_transport_bytes']=[int(l.split('\t')[1]) for l in log_text.splitlines() if l.startswith('TRANSPORT\t')]
            row['observer_allocations']=[list(map(int,l.split('\t')[1:])) for l in log_text.splitlines() if l.startswith('OBSERVER\t')]
            row['phase']=[int(l.split('\t')[1]) for l in log_text.splitlines() if l.startswith('PHASE\t')]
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
                    if len(row['observer_allocations'])!=len(lines):raise RuntimeError('missing observer observations')
                    check=dict(observer_allocation=any(row['observer_allocations'][-1]),family='view' if view else route,steady=False,outcome='Complete',oracle=True,ledger=True,q22=True,d1=True,allocations=counts,copies=copies,expected_copies=expected_copies)
                    policy_gate(check)
                    if route=='host' and not view:
                        if len(row['steady_max'])!=len(lines):raise ValueError('missing steady windows')
                        policy_gate(dict(check,steady=True,allocations=row['steady_max'][-1]))
                observations(lines,name,args.timings)
                if args.timings:
                    ns=[int(a[3]) for a in lines[2:7]]
                    row['nanoseconds']=dict(raw=ns,min=min(ns),median=statistics.median(ns),max=max(ns))
                    data=json.loads((HERE/'matrix.json').read_text())[name]
                    row['dimensions']=data
                    row['rate_basis']='original retained-text basis; not hardware bytes read' if view else 'core wire only' if route=='core' else 'supplied wire and retained text'
                    bases=('text_bytes',) if view else ('wire_bytes',) if route=='core' else ('wire_bytes','text_bytes')
                    row['rates']={basis:dict(MiB_per_second=(data[basis]/(1<<20))/(statistics.median(ns)/1e9),decimal_Mbit_per_second=(data[basis]*8/1e6)/(statistics.median(ns)/1e9)) for basis in bases if data[basis] and min(ns)>0}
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
    result['accepted_baseline']=accepted_baseline(args.timings,result['outcome'],[r['name'] for r in result['cells']],os.environ)
    shutil.rmtree(out/'probe/target',ignore_errors=True)
    (out/'report.json').write_text(json.dumps(result,indent=2)+'\n')
    return {'Complete':0,'PolicyFailure':1,'Incomplete':2,'InvalidInstrumentation':3}[result['outcome']]

if __name__=='__main__':raise SystemExit(main())
