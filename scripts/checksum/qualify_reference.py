"""CI ONLY: execute unmodified upstream preparation/signature; fail closed.

No expected artifact is written. A crash, missing case, hash/line/opcode/value
mismatch or platform disagreement leaves qualification OPEN (nonzero exit).
"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import resource
import struct
import subprocess
import tempfile
from oracle import ROOT, REF, PINS
from verify_vectors import verify, digest


def run(args, **kwargs):
    return subprocess.run(args, check=True, timeout=120, **kwargs)


def limits():
    resource.setrlimit(resource.RLIMIT_AS, (256 << 20, 256 << 20))
    resource.setrlimit(resource.RLIMIT_CPU, (3, 3))
    resource.setrlimit(resource.RLIMIT_FSIZE, (4 << 20, 4 << 20))
    resource.setrlimit(resource.RLIMIT_CORE, (0, 0))


def payload(c):
    def sized(b):
        return struct.pack('<I', len(b)) + b
    if c['mode'] == 'raw':
        return sized(bytes.fromhex(c['input']))
    return struct.pack('<I', len(c['input'])) + b''.join(sized(bytes.fromhex(x)) for p in c['input'] for x in p)


def parse(output, expected):
    lines = output.decode('ascii').splitlines()
    assert lines, 'empty reference output'
    head = lines[0].split('\t')
    if expected['outcome'] == 'Refused':
        assert len(lines) == 1 and head[:2] == ['Refused', 'Unavailable'] and len(head) == 3
        # Pinned irig106ch10.h EnStatus: I106_INVALID_PARAMETER = 25.
        assert int(head[2]) == 25
        return {'outcome': 'Refused', 'label': 'Unavailable', 'reason': 'reference rejected version'}
    assert len(head) == 5 and head[0] == 'Calculated' and int(head[4]) == 0
    parsed = [[a, b, int(n)] for a, b, n in (s.split('\t') for s in lines[1:])]
    assert len(parsed) == int(head[3])
    return {'outcome': 'Calculated', 'opcode': int(head[1]), 'signature': int(head[2]), 'lines': parsed}


def sensitivity(tmp, checkout, flags, cases):
    original=(ROOT/'scripts/checksum/reference_wrapper.c').read_text()
    fixtures={c['id']:c for c in cases}
    faults=[
      ('C01-bypass-preparer','TmatsBufferToLines(raw, count, &info);','(void)raw;','raw-simple-1-1'),
      ('C02-ignore-flags','flags = (int)strtol(argv[3], NULL, 10)','flags = 0','raw-groups-1-15'),
      ('C03-ignore-version','version = (int)strtol(argv[2], NULL, 10)','version = 1','edge--1-0'),
      ('C04-stub-signature','    printf("Calculated','    signature = 0;\n    printf("Calculated','raw-simple-1-1'),
      ('C05-byte-order','    printf("Calculated','    signature = __builtin_bswap32(signature);\n    printf("Calculated','raw-simple-1-1'),
      ('C06-repair-case','char *raw = bytes(count);',"char *raw = bytes(count); for(uint32_t i=0;i<count;++i) if(raw[i]=='p')raw[i]='P';",'raw-mixed-case-1-1'),
      ('C07-deduplicate','    uint16_t opcode = 0;','    if(info.ulTmatsLines>1) info.ulTmatsLines=1;\n    uint16_t opcode = 0;','raw-duplicate-1-1'),
      ('C08-false-fail','Refused\\tUnavailable','Refused\\tFailed','edge-2-0'),
    ]
    out=[]
    for name,old,new,case_id in faults:
        assert old in original,(name,'unmatched edit')
        source=tmp/(name+'.c');binary=tmp/name
        source.write_text(original.replace(old,new))
        run(['gcc',*flags,'-I'+str(checkout/'src'),str(source),'-o',str(binary)])
        c=fixtures[case_id]
        with tempfile.TemporaryFile() as output, tempfile.TemporaryFile() as errors:
            executed=subprocess.run([str(binary),c['mode'],str(c['version']),str(c['flags'])],input=payload(c),stdout=output,stderr=errors,timeout=5,preexec_fn=limits,env={**os.environ,'LC_ALL':'C'})
            assert executed.returncode==0,(name,'not a valid output mutant',executed.returncode)
            output.seek(0)
            try:
                result=parse(output.read(),c['expected'])
                rejected=result!=c['expected']
            except (AssertionError,ValueError):
                rejected=True
        assert rejected,(name,'SURVIVED')
        out.append({'mutant':name,'case':case_id,'result':'KILLED by actual reference output acceptance'})
        print(name,'KILLED by reference acceptance',flush=True)
    return out


def main():
    # The contract permits original C execution on CI only; no local opt-out.
    if os.environ.get('GITHUB_ACTIONS') != 'true' or os.environ.get('RUNNER_OS') != 'Linux':
        raise SystemExit('Refused: pinned original reference may execute only on Linux GitHub CI')
    ap = argparse.ArgumentParser()
    ap.add_argument('--output', required=True, type=Path)
    args = ap.parse_args()
    cases = verify()
    args.output.mkdir(parents=True, exist_ok=True)
    report = {'commit': REF, 'locale': 'C', 'wrapper_sha256': digest(ROOT/'scripts/checksum/reference_wrapper.c'), 'profiles': []}
    with tempfile.TemporaryDirectory(prefix='tmats-flex-') as tmp:
        tmp = Path(tmp)
        checkout = tmp/'reference'
        run(['git', 'init', '-q', str(checkout)])
        run(['git', '-C', str(checkout), 'fetch', '--depth=1', 'https://github.com/bbaggerman/irig106lib.git', REF], stdout=subprocess.DEVNULL)
        run(['git', '-C', str(checkout), 'checkout', '-q', '--detach', 'FETCH_HEAD'])
        actual = subprocess.check_output(['git','-C',str(checkout),'rev-parse','HEAD'], text=True).strip()
        assert actual == REF
        for name, pin in PINS.items():
            assert digest(checkout/name) == pin, f'reference hash mismatch {name}'
        report['tree'] = subprocess.check_output(['git','-C',str(checkout),'rev-parse','HEAD^{tree}'], text=True).strip()
        report['source_tree'] = subprocess.check_output(['git','-C',str(checkout),'ls-tree','-r','HEAD'], text=True)
        report['compiler'] = subprocess.check_output(['gcc','--version'], text=True)
        report['compiler_target'] = subprocess.check_output(['gcc','-dumpmachine'], text=True).strip()
        for bits in [64, 32]:
            for char in ['signed', 'unsigned']:
                label = f'{bits}-{char}'
                binary, deps = tmp/label, tmp/(label+'.d')
                flags = [f'-m{bits}', f'-f{char}-char', '-std=c99', '-D_GNU_SOURCE', '-O1', '-ffunction-sections', '-fdata-sections', '-Wl,--gc-sections']
                command = ['gcc', *flags, '-MD', '-MF', str(deps), '-I'+str(checkout/'src'), str(ROOT/'scripts/checksum/reference_wrapper.c'), '-o', str(binary)]
                run(command)
                dependency_paths = deps.read_text().replace('\\\n', '').split(':',1)[1].split()
                dependencies = {str(Path(p).relative_to(checkout)) if Path(p).is_relative_to(checkout) else str(Path(p)): digest(Path(p)) for p in dependency_paths}
                results = []
                for c in cases:
                    with tempfile.TemporaryFile() as output, tempfile.TemporaryFile() as errors:
                        run_result = subprocess.run([str(binary), c['mode'], str(c['version']), str(c['flags'])], input=payload(c), stdout=output, stderr=errors, timeout=5, preexec_fn=limits, env={**os.environ, 'LC_ALL':'C'})
                        assert run_result.returncode == 0, (label,c['id'],'qualification gap',run_result.returncode)
                        assert errors.tell() <= 4 << 20
                        assert output.tell() <= 4 << 20
                        output.seek(0)
                        actual_stdout = output.read()
                        result = parse(actual_stdout, c['expected'])
                    assert result == c['expected'], (label, c['id'], result, c['expected'])
                    results.append({'id':c['id'], 'mode':c['mode'], 'version':c['version'], 'flags':c['flags'], 'input':c['input'], 'wire_sha256':hashlib.sha256(payload(c)).hexdigest(), 'raw_status':int(actual_stdout.splitlines()[0].split(b'\t')[-1]), 'raw_stdout_sha256':hashlib.sha256(actual_stdout).hexdigest(), 'result':result})
                assert len(results) == len(cases) == 1094
                (args.output/(label+'.json')).write_text(json.dumps(results, indent=2)+'\n')
                report['profiles'].append({'label':label,'command':command,'dependencies':dependencies,'binary_sha256':digest(binary),'cases':len(results)})
                if label == '64-signed':
                    report['sensitivity'] = sensitivity(tmp, checkout, flags, cases)

                print(f'Qualified {label}: {len(results)} exact case IDs, raw preparation + direct lines + signature/opcode', flush=True)
    report['case_manifest_sha256'] = digest(ROOT/'crates/irig106-tmats/tests/data/checksum/manifest.json')
    report['status'] = 'Calculated: reference qualification only; no standard SHA verification or Rust flex support'
    (args.output/'provenance.json').write_text(json.dumps(report, indent=2)+'\n')


if __name__ == '__main__':
    main()
