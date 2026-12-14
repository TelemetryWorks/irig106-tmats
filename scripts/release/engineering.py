"""Unsigned release engineering ONLY: no authentication, signing or upload code.
All subprocesses are fixed Cargo/read-only commands. This module deliberately
has no publication/activation command. #291 writer policy is independent.
"""
import argparse
import gzip
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import tarfile
import tempfile
import tomllib
import urllib.request

ROOT = Path(__file__).resolve().parents[2]
REPOSITORY = 'TelemetryWorks/irig106-tmats'
RUST_VERSION = '1.100.1'
SBOM_VERSION = '0.5.9'  # Existing org/core release tool, not a project dependency.
PACKAGES = ('irig106-tmats', 'irig106-tmats-cli')
KNOWN_GOOD = '61da023e3fbd8212095e55be1fbff57ee52432870202fdc9a29c42f1c2cf5789'
CHECKOUT = 'actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1'
AUTH = 'rust-lang/crates-io-auth-action@3268eb413133e2960fa4ae0e963ca76380c54cd9'
GUARD = "${{ false && needs.gate.outputs.publish == 'true' && github.event_name == 'push' && github.ref_type == 'tag' && startsWith(github.ref, 'refs/tags/v') }}"
ACTIONS = {CHECKOUT, AUTH, 'dtolnay/rust-toolchain@683b588c487a69d01f6c6ddf40f036ff682cc2c8', 'actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9', 'actions/download-artifact@9000827ccba6bdab643e8b6fd33ac0654aef8333'}
STOP = 'echo "ENGINEERING LOCK: owner authorization and reviewed activation required" >&2; exit 1'
# Exact shell programs, not substrings: appended commands, aliases and new
# jobs cannot bypass the helper's dry-run boundary. Review additions here.
RUN_COMMANDS = frozenset({
    STOP,
    'test "$REQUESTED_PUBLISH" = false',
    'python3 scripts/release/engineering.py policy',
    'python3 scripts/release/engineering.py plan',
    'python3 scripts/release/engineering.py known-good',
    'python3 scripts/release/engineering.py compare --bundle "$RUNNER_TEMP/candidate"',
    'python3 scripts/release/engineering.py packages --out "$RUNNER_TEMP/crates"',
    'python3 scripts/release/engineering.py freeze --inputs "$RUNNER_TEMP/inputs" --out "$RUNNER_TEMP/bundle"',
    'python3 scripts/release/engineering.py binary --out "$RUNNER_TEMP/native"',
    'cargo install cargo-cyclonedx --version 0.5.9 --locked',
})
WORKFLOWS = ('trusted-publishing.yml', 'build-binaries.yml', 'build-binaries-core.yml')
# ci.yml and on-demand.yml are reviewed CI/tool workflows. The seven-file
# inventory stays closed; their bodies remain outside the three release files.
REVIEWED_WORKFLOW_FILES = frozenset({*WORKFLOWS, 'ci.yml', 'on-demand.yml', 'scorecard.yml', 'zizmor.yml'})
WORKFLOW_KEYS = frozenset({'name', 'on', 'permissions', 'concurrency', 'jobs'})
JOB_KEYS = frozenset({'name', 'needs', 'permissions', 'uses', 'with', 'strategy',
                      'runs-on', 'timeout-minutes', 'outputs', 'steps', 'if',
                      'environment', 'defaults', 'env'})
STEP_KEYS = frozenset({'name', 'id', 'run', 'uses', 'with', 'env'})


def require(ok, message):
    if not ok:
        raise ValueError(message)


def run(args):
    require(not (args[:2]==['cargo','publish'] and '--dry-run' not in args), 'engineering never uploads crates')
    try:
        return subprocess.run(args, cwd=ROOT, check=True, text=True, capture_output=True, timeout=600).stdout.strip()
    except subprocess.CalledProcessError as error:
        raise RuntimeError('engineering command failed: '+str(args)+'\n'+error.stderr[-8192:]) from error


def digest(path):
    h=hashlib.sha256()
    with path.open('rb') as f:
        for block in iter(lambda:f.read(1<<20), b''):
            h.update(block)
    return h.hexdigest()


def version():
    manifest=tomllib.loads((ROOT/'Cargo.toml').read_text())
    v=manifest['workspace']['package']['version']
    require(re.fullmatch(r'\d+\.\d+\.\d+',v), 'stable workspace version required')
    require(manifest['workspace']['dependencies']['irig106-tmats']['version']=='='+v, 'exact internal pin')
    for name,path in zip(PACKAGES,['crates/irig106-tmats/Cargo.toml','apps/irig106-tmats-cli/Cargo.toml']):
        p=tomllib.loads((ROOT/path).read_text())['package']
        require(p['name']==name and p['version']=={'workspace':True}, 'lockstep members')
    return v


def identity():
    sha=run(['git','rev-parse','HEAD'])
    require(re.fullmatch('[0-9a-f]{40}',sha), 'source SHA')
    expected=os.environ.get('GITHUB_SHA',sha)
    require(sha==expected, 'checkout must be immutable event SHA')
    return sha


def rust():
    actual=run(['rustc','--version']).split()[1]
    require(actual==RUST_VERSION, 'exact engineering Rust toolchain')
    return actual


def plan(event, repository, sha):
    require(event=='workflow_dispatch', 'manual engineering event only; never PR or tag push')
    require(repository==REPOSITORY, 'repository identity')
    require(re.fullmatch('[0-9a-f]{40}',sha), 'event SHA')
    # No input, variable, tag, registration or environment can turn this true.
    return {'version':version(),'publish':'false','source-sha':sha,'rust-version':RUST_VERSION,
            'mode':'unsigned engineering only; not release eligibility'}


def load_workflow(path):
    # JSON is a strict subset of YAML. Only whole-line leading comments are
    # permitted, so inspection needs no new YAML/Python dependency.
    def unique(pairs):
        result={}
        for key,value in pairs:
            require(key not in result,'duplicate workflow key');result[key]=value
        return result
    return json.loads('\n'.join(x for x in path.read_text().splitlines() if not x.startswith('#')),object_pairs_hook=unique)


def check_workflow_inventory(directory):
    entries=list(directory.iterdir())
    require({p.name for p in entries}==REVIEWED_WORKFLOW_FILES,'workflow directory inventory requires review')
    require(all(p.is_file() and not p.is_symlink() for p in entries),'reviewed workflows must be regular files')


def policy():
    directory=ROOT/'.github/workflows'
    check_workflow_inventory(directory)
    check_policy({x:load_workflow(directory/x) for x in WORKFLOWS})


def check_policy(configs):
    require(set(configs)==set(WORKFLOWS),'exact engineering policy scope')
    top,build,core=(configs[x] for x in WORKFLOWS)
    require(top['name']=='Trusted publishing', 'registered workflow name')
    require(top['on']=={'workflow_dispatch':{}}, 'no PR/push/release/call/arming input trigger')
    require(set(top['jobs'])=={'gate','build','publish','github-release','verify','publish-path-check'}, 'binary variant jobs; no top-level attest')
    require(top['jobs']['build']['uses']=='$/.github/workflows/build-binaries.yml','self-contained reusable builder')
    require(build['on']=={'workflow_call':{'inputs':{'publish':{'type':'boolean','required':True}},'outputs':{'rust-version':{'value':'${{ jobs.bundle.outputs.rust-version }}'}}}}, 'builder inputs cannot select signing artifacts')
    require(core['on']=={'workflow_call':{'inputs':{'os':{'type':'string','required':True}}}}, 'core build input boundary')
    calls={
        ('trusted-publishing.yml','build'):('$/.github/workflows/build-binaries.yml',{'publish':"${{ needs.gate.outputs.publish == 'true' }}"}),
        ('build-binaries.yml','native'):('$/.github/workflows/build-binaries-core.yml',{'os':'${{ matrix.os }}'}),
    }
    for workflow,wf in configs.items():
        require(set(wf)<=WORKFLOW_KEYS,'only reviewed workflow keys; no env or defaults')
        serialized=json.dumps(wf)
        require(not re.search(r'\bsecrets\b',serialized,re.I),'no secret expression at any workflow scope')
        require(not re.search(r'\bvars\b',serialized,re.I),'no repository variable context at any workflow scope')
        require(not re.search(r'\bCARGO_(?:REGISTRY|REGISTRIES_[A-Z0-9_]+)_TOKEN\b',serialized),'no registry credential variable at any workflow scope')
        require(wf['permissions']=={'contents':'read'}, 'no write/OIDC permission anywhere in engineering')
        for name,job in wf['jobs'].items():
            require(set(job)<=JOB_KEYS,'only reviewed job keys; no container or services')
            if 'runs-on' in job:
                expected='${{ inputs.os }}' if (workflow,name)==('build-binaries-core.yml','native') else 'ubuntu-24.04'
                require(job['runs-on']==expected,'only reviewed hosted runner selection')
            if 'defaults' in job:
                require((workflow,name)==('build-binaries-core.yml','native') and job['defaults']=={'run':{'shell':'bash'}},'only exact core bash defaults')
            if 'env' in job:
                require((workflow,name)==('build-binaries-core.yml','native') and job['env']=={'CARGO_BUILD_JOBS':'2'},'only exact core build environment')
            if 'uses' in job:
                require((job['uses'],job.get('with'))==calls.get((workflow,name)),'only reviewed same-commit reusable calls and inputs')
            require(job.get('permissions',{'contents':'read'})=={'contents':'read'},'job must be read-only')
            require('secrets' not in job, 'no inherited secrets')
            for step in job.get('steps',[]):
                require(set(step)<=STEP_KEYS,'only reviewed step keys; no shell override')
                if 'env' in step:
                    require((workflow,name)==('build-binaries.yml','preflight') and step.get('run')=='test "$REQUESTED_PUBLISH" = false' and step['env']=={'REQUESTED_PUBLISH':'${{ inputs.publish }}'},'only exact preflight step environment')
                if 'run' in step:
                    require(step['run'] in RUN_COMMANDS,'only exact reviewed engineering commands; no shell publication route')
                if 'uses' in step:
                    require(re.fullmatch(r'[^@]+@[0-9a-f]{40}',step['uses']) and step['uses'] in ACTIONS, 'approved full action SHA')
                if step.get('uses')==CHECKOUT:
                    require(step['with']=={'ref':'${{ github.sha }}','persist-credentials':False},'event SHA checkout; no persisted credentials')
    for name,needs in [('publish',['gate','build']),('github-release',['gate','publish']),('verify',['gate','github-release'])]:
        j=top['jobs'][name]
        require(j['if']==GUARD and j['needs']==needs, 'independent hard-stop/tag guards and direct gate needs')
        require(j['steps'][0]=={'name':'Engineering lock','run':STOP}, 'unconditional stop before any auth/action')
    p=top['jobs']['publish']
    require(p['environment']=='crates-io','protected registered environment')
    require([s.get('uses') for s in p['steps'][1:]]==[AUTH,AUTH], 'full SHA auth reservation per library/CLI wave')
    require(all(set(s)=={'name','id','uses'} for s in p['steps'][1:]),'no compile/upload/token or alternate-registry inputs in publish skeleton')
    signer=build['jobs']['attest']
    require(signer['if']=="${{ false && inputs.publish && github.event_name == 'push' && github.ref_type == 'tag' && startsWith(github.ref, 'refs/tags/v') }}", 'nested independent signing lock')
    require(signer['steps']==[{'name':'Engineering lock','run':STOP}], 'no signing action/code')
    serialized=json.dumps(configs)
    require('CARGO_REGISTRY_TOKEN' not in serialized and '"id-token"' not in serialized and '"attestations"' not in serialized,'no registry token or OIDC/signing capability')
    for name in ['github-release','verify']:
        require(top['jobs'][name]['steps']==[{'name':'Engineering lock','run':STOP}], 'release routes inert')
    require(core['jobs']['native']['if']=='''${{ contains(fromJSON('["ubuntu-24.04","windows-2022","macos-15"]'), inputs.os) }}''','hosted runner allowlist before scheduling')
    require(top['jobs']['publish-path-check']['needs']==['gate','build'],'same candidate dependency')
    require(top['jobs']['publish-path-check']['if']=="${{ needs.gate.outputs.publish == 'false' }}",'unsigned comparison only')


def package(out, verify):
    rust();v=version();identity();out.mkdir(parents=True,exist_ok=True)
    if verify:
        # Existing CI's workspace staging supports the unpublished exact CLI pin.
        run(['cargo','publish','--workspace','--locked','--dry-run'])
    run(['cargo','package','--workspace','--locked','--no-verify'])
    for name in PACKAGES:
        p=ROOT/'target/package'/f'{name}-{v}.crate'
        require(p.is_file() and not p.is_symlink(),'candidate archive')
        shutil.copyfile(p,out/p.name)


def binary(out):
    rust();v=version();sha=identity();out.mkdir(parents=True,exist_ok=True)
    details=run(['rustc','-vV']);target=next(x.split(': ',1)[1] for x in details.splitlines() if x.startswith('host: '))
    require(re.fullmatch('[a-zA-Z0-9_-]+',target),'native target')
    run(['cargo','build','--release','--locked','--all-features','-p',PACKAGES[1],'--target',target])
    exe=ROOT/'target'/target/'release'/('tmats.exe' if 'windows' in target else 'tmats')
    require(run([str(exe),'--version'])==f'tmats {v} (irig106-tmats {v})','candidate executable version')
    require('Usage:' in run([str(exe),'--help']),'candidate help')
    require(run(['cargo','cyclonedx','--version']).split()[-1]==SBOM_VERSION,'exact SBOM generator')
    app=ROOT/'apps/irig106-tmats-cli'
    require(not (app/'tmats_bin.cdx.json').exists(),'refuse to overwrite an existing SBOM')
    run(['cargo','cyclonedx','--manifest-path',str(app/'Cargo.toml'),'--all-features','--target',target,'--describe','binaries','--format','json','--spec-version','1.5'])
    boms=[app/'tmats_bin.cdx.json'] if (app/'tmats_bin.cdx.json').is_file() else []
    require(len(boms)==1,'exactly one binary SBOM')
    bom=json.loads(boms[0].read_text());require(bom['bomFormat']=='CycloneDX','SBOM format')
    stem=f'tmats-{v}-{target}'
    shutil.copyfile(boms[0],out/f'{stem}.cdx.json')
    boms[0].unlink()  # Only our newly generated file; never package it as CLI source.
    archive=out/f'{stem}.tar.gz'
    with archive.open('wb') as f, gzip.GzipFile(fileobj=f,mode='wb',mtime=0) as z, tarfile.open(fileobj=z,mode='w') as tar:
        for src,name,mode in [(exe,exe.name,0o755),(ROOT/'LICENSE','LICENSE',0o644)]:
            info=tarfile.TarInfo(name);info.size=src.stat().st_size;info.mode=mode
            with src.open('rb') as data:tar.addfile(info,data)
    (out/f'{stem}.build.json').write_text(json.dumps({'source-sha':sha,'version':v,'target':target,'rust-version':RUST_VERSION,'rustc-vV':details,'features':['all-features'],'scope':'engineering native-target smoke only; not platform/release acceptance'},indent=2)+'\n')


def binary_names(targets,v):
    require(isinstance(targets,list) and len(targets)==3 and len(set(targets))==3,'three distinct native targets')
    require(all(isinstance(t,str) and re.fullmatch('[a-zA-Z0-9_-]+',t) for t in targets),'safe target identities')
    families={'windows' if 'windows' in t else 'macos' if 'apple-darwin' in t else 'linux' if 'linux' in t else 'unknown' for t in targets}
    require(families=={'windows','macos','linux'},'native candidate for each promised OS; not release acceptance')
    return {f'tmats-{v}-{t}{s}' for t in targets for s in ['.build.json','.cdx.json','.tar.gz']}


def check_sbom(path,target,v):
    bom=json.loads(path.read_text())
    require(bom.get('bomFormat')=='CycloneDX' and bom.get('specVersion')=='1.5','expected SBOM format/spec')
    c=bom.get('metadata',{}).get('component',{})
    require(c.get('name')=='tmats' and c.get('version')==v and c.get('type')=='application','binary SBOM identity')
    props=bom.get('metadata',{}).get('properties',[])
    require({'name':'cdx:rustc:sbom:target:triple','value':target} in props,'binary SBOM target')


def freeze(inputs,out):
    out.mkdir(parents=True,exist_ok=True)
    files=list(inputs.rglob('*'))
    for p in files:
        require(not p.is_symlink(),'no artifact symlink')
        if p.is_file():
            require(re.fullmatch('[a-zA-Z0-9_.-]+',p.name),'safe flat artifact filename')
            dst=out/p.name;require(not dst.exists(),'no duplicate/colliding artifact names');shutil.copyfile(p,dst)
    v=version();sha=identity()
    require(all((out/f'{name}-{v}.crate').is_file() for name in PACKAGES),'both workspace crates')
    records=list(out.glob('*.build.json'));require(len(records)==3,'three native platform records')
    targets=set()
    expected={f'{n}-{v}.crate' for n in PACKAGES}
    for p in records:
        m=json.loads(p.read_text());t=m['target'];require(m['source-sha']==sha and m['version']==v and m['rust-version']==RUST_VERSION,'same-source/toolchain target evidence')
        require(t not in targets,'distinct native targets');targets.add(t)
        expected|={f'tmats-{v}-{t}{suffix}' for suffix in ['.build.json','.cdx.json','.tar.gz']}
    require(expected=={f'{n}-{v}.crate' for n in PACKAGES}|binary_names(sorted(targets),v),'target/file inventory')
    for t in targets:check_sbom(out/f'tmats-{v}-{t}.cdx.json',t,v)
    require(set(p.name for p in out.iterdir())==expected,'exact candidate inventory; no extra/missing file')
    (out/'engineering.json').write_text(json.dumps({'source-sha':sha,'version':v,'rust-version':RUST_VERSION,'publish':False,'signed':False,'targets':sorted(targets),'files':sorted(expected)},indent=2)+'\n')
    (out/'SHA256SUMS').write_text(''.join(f'{digest(p)}  {p.name}\n' for p in sorted(out.iterdir()) if p.is_file() and p.name!='SHA256SUMS'))
    verify_bundle(out)


def verify_bundle(bundle):
    manifest=bundle/'SHA256SUMS';require(manifest.is_file() and not manifest.is_symlink(),'checksum manifest')
    entries={}
    for line in manifest.read_text().splitlines():
        m=re.fullmatch(r'([0-9a-f]{64})  ([a-zA-Z0-9_.-]+)',line);require(m,'strict SHA256SUMS')
        sha,name=m.groups();require(name not in entries and name!='SHA256SUMS','no duplicate/self checksum');entries[name]=sha
    require(set(p.name for p in bundle.iterdir())==set(entries)|{'SHA256SUMS'},'exact bundle entries')
    for name,sha in entries.items():
        p=bundle/name;require(p.is_file() and not p.is_symlink() and digest(p)==sha,'candidate file hash/type')
    meta=json.loads((bundle/'engineering.json').read_text())
    require(meta['publish'] is False and meta['signed'] is False,'never claim unsigned evidence publishes/signs')
    expected={f'{n}-{meta["version"]}.crate' for n in PACKAGES}|binary_names(meta['targets'],meta['version'])
    require(set(meta['files'])==expected and expected|{'engineering.json'}==set(entries),'independently expected metadata inventory')
    for t in meta['targets']:check_sbom(bundle/f'tmats-{meta["version"]}-{t}.cdx.json',t,meta['version'])
    require(meta['version']==version() and meta['source-sha']==identity() and meta['rust-version']==RUST_VERSION,'bundle immutable source/version/toolchain')
    return meta


def compare(bundle):
    rust();verify_bundle(bundle)
    with tempfile.TemporaryDirectory(prefix='tmats-repackage-') as d:
        d=Path(d);package(d,False)
        for p in d.iterdir():require(p.read_bytes()==(bundle/p.name).read_bytes(),'repackaged .crate differs byte-for-byte')


def known_good():
    fixture=ROOT/'scripts/release/fixtures/irig106-types-0.2.0.crate'
    require(digest(fixture)==KNOWN_GOOD,'trusted Cargo.lock fixture digest')
    url='https://static.crates.io/crates/irig106-types/irig106-types-0.2.0.crate'
    request=urllib.request.Request(url,headers={'User-Agent':'TelemetryWorks-irig106-tmats-release-engineering/1 (read-only)'})
    with urllib.request.urlopen(request,timeout=30) as response:
        require(response.url.startswith('https://static.crates.io/'),'registry download origin')
        data=response.read(fixture.stat().st_size+1);require(len(data)==fixture.stat().st_size and not response.read(1),'bounded known-good archive')
    require(data==fixture.read_bytes(),'served .crate differs from trusted checked-in fixture')
    print(f'known-good irig106-types 0.2.0 {KNOWN_GOOD}: exact bytes; no publication')


def main():
    p=argparse.ArgumentParser();p.add_argument('command',choices=['plan','policy','packages','binary','freeze','compare','known-good']);p.add_argument('--out',type=Path);p.add_argument('--inputs',type=Path);p.add_argument('--bundle',type=Path);a=p.parse_args()
    if a.command=='policy':policy()
    elif a.command=='plan':
        sha=identity();data=plan(os.environ.get('GITHUB_EVENT_NAME'),os.environ.get('GITHUB_REPOSITORY'),sha)
        require(os.environ.get('GITHUB_SHA')==sha,'event-bound plan')
        if os.environ.get('GITHUB_OUTPUT'):
            with open(os.environ['GITHUB_OUTPUT'],'a') as f:f.write(''.join(f'{k}={v}\n' for k,v in data.items() if k!='mode'))
        print(json.dumps(data,indent=2))
    elif a.command=='packages':package(a.out,True)
    elif a.command=='binary':binary(a.out)
    elif a.command=='freeze':freeze(a.inputs,a.out)
    elif a.command=='compare':compare(a.bundle)
    else:known_good()

if __name__=='__main__':main()
