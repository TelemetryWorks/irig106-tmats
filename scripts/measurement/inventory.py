"""Fail-closed source closure. Updating is an explicit review operation, never CI."""
import argparse
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PIN = Path(__file__).with_name('copy-sites.json')
PATTERN = re.compile(r'\b(copy_from_slice|extend_from_slice|to_vec|to_owned|clone|clone_from|from|into|write|write_all|copy|extend|collect)\s*(?:::<[^;]*?>)?\s*\(')

def files(root):
    return sorted(set(root.glob('crates/irig106-tmats/src/**/*.rs')) | set(root.glob('scripts/measurement/*.rs')) | set(root.glob('scripts/measurement/*.py')) | set(root.glob('crates/irig106-tmats/src/**/*.md')) | {root / p for p in ('crates/irig106-tmats/tests/public_core_host/allocator.rs','crates/irig106-tmats/tests/data/checksum/domains.tsv','Cargo.toml','Cargo.lock','.github/workflows/ci.yml','scripts/measurement/matrix.json')})

def describe(root):
    result = {}
    for directory in (root/"crates/irig106-tmats/src",root/"scripts/measurement"):
        if any(p.is_symlink() for p in directory.rglob("*")):
            raise ValueError("InvalidInstrumentation: symlink in source closure")
    for p in files(root):
        if p.is_symlink():raise ValueError("InvalidInstrumentation: symlink source")
        source = p.read_bytes()
        text = source.decode()
        sites = []
        for m in PATTERN.finditer(text):
            line = text.count('\n', 0, m.start()) + 1
            call = text.splitlines()[line - 1].strip()
            # Whole-file hashes also bind aliases, macros and manual loops.
            category = 'reviewed nonpayload/metadata or fixture; no payload hook'
            hook = None
            if p.name == 'document.rs' and call == 'owned.extend_from_slice(source);':
                category, hook = 'standalone source', 'standalone(source.len())'
            elif p.name == 'owned_setup.rs' and call == 'text.extend_from_slice(piece);':
                category, hook = 'new setup TEXT', 'setup(piece.len())'
            elif 'tests' in p.parts or 'measurement' in p.parts or p.name.endswith('_tests.rs'):
                category = 'fixture/oracle/report (outside payload windows)'
            sites.append(dict(line=line, primitive=m.group(1), fingerprint=hashlib.sha256(call.encode()).hexdigest(), source=call, category=category, hook=hook))
        result[str(p.relative_to(root))] = dict(sha256=hashlib.sha256(source).hexdigest(), total=len(sites), sites=sites)
    return dict(version=1, files=result)

def check(root=ROOT, pin=PIN):
    actual = describe(root)
    expected = json.loads(pin.read_text())
    if actual != expected:
        paths = sorted(k for k in actual['files'].keys() | expected['files'].keys() if actual['files'].get(k) != expected['files'].get(k))
        raise ValueError('InvalidInstrumentation: reviewed copy inventory drift: ' + ', '.join(paths))
    return actual

if __name__ == '__main__':
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument('--review-update', action='store_true', help='write a candidate inventory; review every diff before committing')
    args = parser.parse_args()
    if args.review_update:
        PIN.write_text(json.dumps(describe(ROOT), indent=2) + '\n')
    else:
        print(f"copy inventory: {len(check()['files'])} pinned files")
