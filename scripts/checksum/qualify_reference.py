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
        assert int(head[2]) != 0
        return {'outcome': 'Refused', 'label': 'Unavailable', 'reason': 'reference rejected version'}
    assert len(head) == 5 and head[0] == 'Calculated' and int(head[4]) == 0
    parsed = [[a, b, int(n)] for a, b, n in (s.split('\t') for s in lines[1:])]
    assert len(parsed) == int(head[3])
    return {'outcome': 'Calculated', 'opcode': int(head[1]), 'signature': int(head[2]), 'lines': parsed}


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
                command = ['gcc', *flags, '-MMD', '-MF', str(deps), '-I'+str(checkout/'src'), str(ROOT/'scripts/checksum/reference_wrapper.c'), '-o', str(binary)]
                run(command)
                dependency_paths = deps.read_text().replace('\\\n', '').split(':',1)[1].split()
                dependencies = {str(Path(p).relative_to(checkout)) if Path(p).is_relative_to(checkout) else str(Path(p).relative_to(ROOT)): digest(Path(p)) for p in dependency_paths}
                results = []
                for c in cases:
                    with tempfile.TemporaryFile() as output:
                        run_result = subprocess.run([str(binary), c['mode'], str(c['version']), str(c['flags'])], input=payload(c), stdout=output, stderr=subprocess.PIPE, timeout=5, preexec_fn=limits, env={**os.environ, 'LC_ALL':'C'})
                        assert run_result.returncode == 0, (label,c['id'],'qualification gap',run_result.returncode,run_result.stderr)
                        assert output.tell() <= 4 << 20
                        output.seek(0)
                        result = parse(output.read(), c['expected'])
                    assert result == c['expected'], (label, c['id'], result, c['expected'])
                    results.append({'id':c['id'], 'result':result})
                assert len(results) == len(cases) == 1094
                (args.output/(label+'.json')).write_text(json.dumps(results, indent=2)+'\n')
                report['profiles'].append({'label':label,'command':command,'dependencies':dependencies,'binary_sha256':digest(binary),'cases':len(results)})
                print(f'Qualified {label}: {len(results)} exact case IDs, raw preparation + direct lines + signature/opcode', flush=True)
    report['case_manifest_sha256'] = digest(ROOT/'crates/irig106-tmats/tests/data/checksum/manifest.json')
    report['status'] = 'Calculated: reference qualification only; no standard SHA verification or Rust flex support'
    (args.output/'provenance.json').write_text(json.dumps(report, indent=2)+'\n')


if __name__ == '__main__':
    main()
