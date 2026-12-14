"""Fail-closed source inventory. Discovery NEVER approves an attribution."""
import argparse
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
PIN = Path(__file__).with_name('copy-sites.json')
ATTRIBUTIONS = Path(__file__).with_name('attributions.json')
PATTERN = re.compile(r'\b(copy_from_slice|extend_from_slice|extend_from_within|clone_from_slice|copy_within|to_vec|to_owned|clone|clone_from|from|into|write|write_all|copy|extend|collect|append|read_exact|read_to_end|splice|resize|concat)\s*(?:::<[^;]*?>)?\s*\(')
RAW_LITERAL=re.compile(r'(?:br|r)(#{0,255})"')
CHAR_LITERAL=re.compile(r"'(?:\\(?:x[0-9a-fA-F]{2}|u\{[^}]+\}|.)|[^'\\\n])'")

CATEGORIES = {'fixture', 'metadata', 'standalone source', 'new setup TEXT', 'old retained TEXT', 'other payload', 'out-of-scope'}


def files(root):
    return sorted(set(root.glob('crates/irig106-tmats/src/**/*.rs')) | set(root.glob('scripts/measurement/*.rs')) | set(root.glob('scripts/measurement/*.py')) | set(root.glob('crates/irig106-tmats/src/**/*.md')) | {root / p for p in ('crates/irig106-tmats/tests/public_core_host/allocator.rs','crates/irig106-tmats/tests/data/checksum/domains.tsv','Cargo.toml','Cargo.lock','.github/workflows/ci.yml','.github/workflows/on-demand.yml','scripts/measurement/matrix.json','scripts/measurement/attributions.json')})


def rust_mask(text):
    """Mask comments/literals for brace matching, preserving offsets/newlines.

    This classifies cfg(test) module LOCATION only, never payload types or sites.
    """
    out = list(text)
    i = 0
    while i < len(text):
        end = None
        if text.startswith('//', i):
            end = text.find('\n', i)
            if end < 0: end = len(text)
        elif text.startswith('/*', i):
            end, depth = i + 2, 1
            while end < len(text) and depth:
                if text.startswith('/*', end): depth += 1; end += 2
                elif text.startswith('*/', end): depth -= 1; end += 2
                else: end += 1
            if depth: raise ValueError('unterminated Rust comment')
        else:
            raw = RAW_LITERAL.match(text,i) if text[i]=='r' or text.startswith('br',i) else None
            if raw:
                close = '"' + raw[1]
                pos = text.find(close, raw.end())
                if pos < 0: raise ValueError('unterminated Rust raw literal')
                end = pos + len(close)
            elif text[i] == '"':
                end = i + 1
                while end < len(text):
                    if text[end] == '\\': end += 2
                    elif text[end] == '"': end += 1; break
                    else: end += 1
                else: raise ValueError('unterminated Rust string')
            elif text[i] == "'":
                char = CHAR_LITERAL.match(text,i)
                if char: end = char.end()
        if end is None: i += 1; continue
        for n in range(i, end):
            if out[n] != '\n': out[n] = ' '
        i = end
    return ''.join(out)


def fixture_ranges(text, mask=None):
    if mask is None:mask = rust_mask(text)
    pattern = r'#\s*\[\s*(?:cfg\s*\(\s*test\s*\)|test)\s*\]\s*(?:#\[[^\]]*\]\s*)*[^;{]*\{'
    ranges = []
    for m in re.finditer(pattern, mask, re.DOTALL):
        depth, pos = 1, m.end()
        while pos < len(mask) and depth:
            depth += (mask[pos] == '{') - (mask[pos] == '}')
            pos += 1
        if depth: raise ValueError('unbalanced cfg(test) module')
        ranges.append((m.start(), pos))
    return ranges


def describe(root, attribution_file=None):
    table_path = attribution_file or root / 'scripts/measurement/attributions.json'
    table = json.loads(table_path.read_text()) if table_path.exists() else {}
    result = {}
    for directory in (root/'crates/irig106-tmats/src', root/'scripts/measurement'):
        if any(p.is_symlink() for p in directory.rglob('*')):
            raise ValueError('InvalidInstrumentation: symlink in source closure')
    for p in files(root):
        if p.is_symlink(): raise ValueError('InvalidInstrumentation: symlink source')
        source = p.read_bytes()
        text = source.decode()
        path = str(p.relative_to(root))
        mask = rust_mask(text) if p.suffix == '.rs' else None
        ranges = fixture_ranges(text, mask) if p.suffix == '.rs' else []
        occurrences = {}
        sites = []
        lines = text.splitlines()
        for m in (PATTERN.finditer(text) if p.suffix in ('.rs', '.py') else []):
            line = text.count('\n', 0, m.start()) + 1
            call = lines[line - 1].strip()
            scope = 'fixture' if ('tests' in p.parts or 'measurement' in p.parts or p.name.endswith('_tests.rs') or p.name == 'tests.rs' or path in ('crates/irig106-tmats/src/phase_trust/guide_examples.rs','crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/reference.rs') or (mask is not None and mask[m.start()].isspace()) or any(a <= m.start() < b for a, b in ranges)) else 'production'
            identity=scope+'\n'+call
            occurrence=occurrences.get(identity,0);occurrences[identity]=occurrence+1
            fingerprint = hashlib.sha256((identity+'\n'+str(occurrence)).encode()).hexdigest()
            approval = table.get(path, {}).get(fingerprint)
            category, hook, rationale = 'UNREVIEWED', None, None
            if approval is not None:
                category = approval.get('category')
                hook, rationale = approval.get('hook'), approval.get('rationale')
                if category not in CATEGORIES or not rationale:
                    raise ValueError('InvalidInstrumentation: invalid explicit attribution: ' + path)
                if category == 'fixture' and scope != 'fixture':
                    raise ValueError('InvalidInstrumentation: production site labelled fixture: ' + path)
                if category in CATEGORIES - {'fixture', 'metadata', 'out-of-scope'} and not hook:
                    raise ValueError('InvalidInstrumentation: payload attribution lacks hook: ' + path)
            sites.append(dict(line=line, primitive=m.group(1), fingerprint=fingerprint, source=call, scope=scope, category=category, hook=hook, rationale=rationale))
        result[path] = dict(sha256=hashlib.sha256(source).hexdigest(), total=len(sites), sites=sites)
    return dict(version=2, files=result)


def check(root=ROOT, pin=PIN):
    actual = describe(root)
    unreviewed = [(p, s['line']) for p, f in actual['files'].items() for s in f['sites'] if s['category'] == 'UNREVIEWED']
    if unreviewed:
        raise ValueError('InvalidInstrumentation: UNREVIEWED copy attribution: ' + repr(unreviewed))
    table = json.loads((root/'scripts/measurement/attributions.json').read_text())
    live = {(p, s['fingerprint']) for p, f in actual['files'].items() for s in f['sites']}
    stale = [(p, fingerprint) for p, entries in table.items() for fingerprint in entries if (p, fingerprint) not in live]
    if stale:
        raise ValueError('InvalidInstrumentation: stale copy attribution: ' + repr(stale))
    expected = json.loads(pin.read_text())
    if actual != expected:
        paths = sorted(k for k in actual['files'].keys() | expected['files'].keys() if actual['files'].get(k) != expected['files'].get(k))
        raise ValueError('InvalidInstrumentation: reviewed copy inventory drift: ' + ', '.join(paths))
    return actual


if __name__ == '__main__':
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument('--review-update', action='store_true', help='write candidate inventory, preserving UNREVIEWED; never edits attributions.json')
    args = parser.parse_args()
    if args.review_update:
        PIN.write_text(json.dumps(describe(ROOT), indent=2) + '\n')
    else:
        print(f"copy inventory: {len(check()['files'])} pinned files")
