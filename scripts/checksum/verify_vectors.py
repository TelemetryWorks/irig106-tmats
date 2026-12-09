"""Read-only artifact acceptance. Never regenerate expectations here."""
import hashlib
import json
from pathlib import Path
from oracle import DATA, ROOT, REF, PINS, NIST, RSP_SHA, flex_cases, domains


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def verify(data=DATA):
    manifest = json.loads((data / 'manifest.json').read_text())
    assert manifest['reference'] == REF
    assert manifest['reference_files'] == PINS
    assert [(n['name'], n['url'], n['sha256']) for n in manifest['nist_sources']] == NIST
    assert manifest['nist_member']['sha256'] == RSP_SHA
    assert manifest['files'].keys() == {'SHA256ShortMsg.rsp', 'domains.tsv', 'flex.json', 'backend-provenance.json'}
    for name, pin in manifest['files'].items():
        assert digest(data / name) == pin, f'changed artifact {name}'
    assert digest(ROOT / 'scripts/checksum/oracle.py') == manifest['oracle_sha256']
    assert digest(ROOT / 'scripts/checksum/generate_vectors.py') == manifest['generator_sha256']
    document = json.loads((data / 'flex.json').read_text())
    assert document['reference'] == REF
    cases = document['cases']
    assert len(cases) == manifest['flex_cases'] == 1094
    assert len({c['id'] for c in cases}) == len(cases)
    assert cases == flex_cases(), 'independent oracle disagrees with fixed expectations'
    rows = (data / 'domains.tsv').read_text().splitlines()
    assert len(rows) - 1 == manifest['domain_cases'] == len(domains()) == 12
    for row, (name, raw, exclusion, preimage) in zip(rows[1:], domains()):
        fields = row.split('\t')
        assert fields[:5] == [name, raw.hex(), '-1' if exclusion is None else str(exclusion[0]), '-1' if exclusion is None else str(exclusion[1]), preimage.hex()]
    assert digest(data / 'SHA256ShortMsg.rsp') == RSP_SHA
    from trace_vectors import traces
    trace_pin = json.loads((data / 'arithmetic-manifest.json').read_text())
    assert digest(data / 'arithmetic-traces.json') == trace_pin['artifact_sha256']
    assert digest(ROOT / 'scripts/checksum/trace_vectors.py') == trace_pin['generator_sha256']
    assert trace_pin['cases'] == 11
    assert json.loads((data / 'arithmetic-traces.json').read_text()) == traces()
    return cases


if __name__ == '__main__':
    cases = verify()
    print(f'Checked immutable artifacts: {len(cases)} flex, 12 domain, 65 NIST vectors; SHA kernel deferred')
