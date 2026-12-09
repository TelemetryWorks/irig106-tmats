"""Independent qualification model; no Rust, crate imports or reference execution.

Compatibility facts: original irig106lib 1e9c5d73 i106_decode_tmats.c
TmatsBufferToLines / enI106_Tmats_Signature / Fletcher32. Tokens below are
compatibility strings, not Chapter 9 definitions. ASCII C locale only.
"""
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / 'crates/irig106-tmats/tests/data/checksum'
REF = '1e9c5d731566c20868e94d6617faa3e1f4d594a4'
PINS = {
 'src/i106_decode_tmats.c': '2aeee0e61f42619292061398d06e8a641040017b9a92fad2c6621d745265a177',
 'src/i106_decode_tmats.h': '7fa5357bb3ae88dabcc4b9256e00ef9106fa3929bacdf2cb8b222c8ade34a8dd',
 'src/i106_decode_tmats_common.h': 'f5841b5e36672d65e81da7b131693828c3e78f8661dce894d6b4fec6b8e965ee',
 'src/config.h': '30e727d6d15227c099d7bf4a6267dc55adc53f3e82823be2d130327856ad5ce5',
 'src/i106_stdint.h': '7d068b2566ed1d08033626cd7a8cbd288f24098b29b21ed9f9d7437bf449485b',
 'src/irig106ch10.h': '4dc35f042828768370d601eebd1967a8304b22d2c9db5dfad44eee4e704f7fc8',
 'src/i106_decode_tmats_g.h': '7561d6762ed9a04002b35eabc868d60229a1de37000d3af91d08dafc5d2f7713',
 'src/i106_decode_tmats_r.h': '5e9de001467df8047799820f59772893395f4548452c69e13b3feda3de647915',
 'src/i106_decode_tmats_m.h': '7154c92b406430f773860c1f8b945800ee0847d6d4d80903a44141f2884c9b90',
 'src/i106_decode_tmats_p.h': '76658ae04b17743c4e19a577148bd3505b61883102dafac50582e468b7f63637',
 'src/i106_decode_tmats_b.h': 'c0aadd285605155e5ef839cbecfc7d8aa49138fbcdc4e6b501310cb7bc1a7d25',
 'src/i106_decode_tmats_c.h': '5acaa2b4c396ccf063e46008aeedfac3163581eef1b70a1d16f4de804cb06011',
 'src/i106_decode_tmats_d.h': 'ce49b5680a0240c115c8d345ab59ffc67e3f544e01c87685d8e95f4c7f0c3cee',
}
NIST = [
 ('fips180-4.pdf', 'https://nvlpubs.nist.gov/nistpubs/FIPS/NIST.FIPS.180-4.pdf', '0455b406d89648d20cbde375561e19c245b9815e894164c2670772e3d54deb82'),
 ('SHA256.pdf', 'https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Standards-and-Guidelines/documents/examples/SHA256.pdf', '7006b6549dad2fc8c6f29417a921f2e48208157ef496a7e1e1d7d17c5cc1e7db'),
 ('shabytetestvectors.zip', 'https://csrc.nist.gov/CSRC/media/Projects/Cryptographic-Algorithm-Validation-Program/documents/shs/shabytetestvectors.zip', '929ef80b7b3418aca026643f6f248815913b60e01741a44bba9e118067f4c9b8'),
]
RSP_SHA = '75e1cb83994638481808e225b9eb0c1ebd0c232d952ac42b61abce6363be283c'
RSP_MEMBER = 'shabytetestvectors/SHA256ShortMsg.rsp'


def token(buf, pos, delimiters):
    while pos < len(buf) and buf[pos] in delimiters:
        pos += 1
    start = pos
    while pos < len(buf) and buf[pos] not in delimiters:
        pos += 1
    return (buf[start:pos] if pos > start else None), min(pos + 1, len(buf))


def prepare(raw):
    """Byte-loop derivation, independently written; compare with REAL C output."""
    segments, line = [], bytearray()
    for b in raw:
        if b not in (10, 13):
            line.append(b)
        if b == 59 and line.split(b'\0', 1)[0]:
            segments.append(bytes(line))
            line.clear()
    if line:
        segments.append(bytes(line))
    out = []
    for segment in segments:
        segment = segment.split(b'\0', 1)[0]
        name, pos = token(segment, 0, b':')
        value, _ = token(segment, pos, b';')
        if name is not None and value is not None:
            out.append((name, value))
    return out


def upper(b):
    return bytes(x - 32 if 97 <= x <= 122 else x for x in b)


EXACT_R = {b'RI'+str(i).encode() for i in range(1, 11)} | {
    b'DPOC1', b'DPOC2', b'DPOC3', b'MPOC1', b'MPOC2', b'MPOC3', b'MPOC4',
    b'RIM\\N', b'RMM\\N',
}
PREFIX_R = (b'RIMI-', b'RIMS-', b'RIMF-', b'RMMID-', b'RMMS-', b'RMMF-')


def selected(line, flags):
    name, value = line
    original = upper(name.split(b'\0', 1)[0] + b':' + value.split(b'\0', 1)[0] + b';')
    code_name, pos = token(original, 0, b':')
    data, _ = token(original, pos, b';')
    if code_name is None or data is None:
        return None
    if not flags & 3 and code_name == b'COMMENT':
        return None
    section, pos = token(code_name, 0, b'\\')
    code, _ = token(code_name, pos, b':')
    if code is None:
        return None
    if not flags & 3 and code == b'COM':
        return None
    if not flags & 1 and section.startswith(b'R') and (code in EXACT_R or code.startswith(PREFIX_R)):
        return None
    if not flags & 5 and section.startswith(b'V'):
        return None
    if not flags & 9 and section.startswith(b'G'):
        return None
    return original


def fletcher(data):
    # Two mathematical residues, NOT a whole-document library checksum.
    words = [sum(b << (8*j) for j, b in enumerate(data[i:i+2])) for i in range(0, len(data), 2)]
    a = sum(words) % 65535
    b = sum((len(words)-i)*w for i, w in enumerate(words)) % 65535
    return (b << 16) | a


def expected(mode, source, version, flags):
    if version > 1:
        return {'outcome': 'Refused', 'label': 'Unavailable', 'reason': 'reference rejected version'}
    lines = prepare(source) if mode == 'raw' else [(a.split(b'\0', 1)[0], b.split(b'\0', 1)[0]) for a, b in source]
    values = [0 if selected(p, flags) is None else fletcher(selected(p, flags)) for p in lines]
    return {'outcome': 'Calculated', 'opcode': ((flags & 15) << 4) | ((version or 1) & 15),
            'signature': sum(values) % (1 << 32),
            'lines': [[a.hex(), b.hex(), n] for (a, b), n in zip(lines, values)]}


def seeds():
    samples = [
        ('empty', b''), ('simple', b'P-1\\X:a;'),
        ('comments', b'COMMENT:a;G\\COM:b;P-1\\COM:c;P-1\\COM-1:d;'),
        ('groups', b'G\\PN:test;V-1\\X:vendor;P-1\\X:ascii;'),
        ('d7', b'R-1\\DPOC1:a;R-1\\DPOC2:a;R-1\\DPOC3:a;R-1\\DPOC4:a;R-1\\MPOC4:a;'),
        ('neighbors', b'R-1\\RI10:x;R-1\\RI11:x;R-1\\RIM\\N:2;R-1\\RIMI-1:y;R-1\\RIMIx:y;'),
        ('r-prefixes', b'R-1\\RIMS-1:a;R-1\\RIMF-1:b;R-1\\RMM\\N:1;R-1\\RMMID-1:x;R-1\\RMMS-1:y;R-1\\RMMF-1:z;'),
        ('r-exact', b''.join(b'R-1\\RI'+str(i).encode()+b':x;' for i in range(1, 11))),
        ('mixed-case', b'p-1\\x:AbcDeF;'), ('controls', b'\r\nP-1\\X:a\rb\nc\td;'),
        ('nul-value', b'P-1\\X:a\0b;P-1\\Y:c;'), ('nul-first', b'\0P-1\\X:a;P-1\\Y:c;'),
        ('high-bytes', b'P-1\\X:\x80\xffa;'), ('unterminated', b'P-1\\X:a'),
        ('empty-malformed', b';;NO_COLON;P-1\\X:;:orphan;P-1\\Y:z;'),
        ('whitespace', b' P-1\\X : a ;P-1\\X: a;'), ('colon-value', b'P-1\\X:a:b:c;'),
        ('backslashes', b'P-1\\\\X:a;P-1\\X\\Y:b;'), ('bare', b'X:a;COMMENT:a;'),
        ('odd', b'P-1\\X:ab;'), ('even', b'P-1\\X:a;'),
        ('permutation-a', b'P-1\\X:a;P-1\\Y:b;'), ('permutation-b', b'P-1\\Y:b;P-1\\X:a;'),
        ('duplicate', b'P-1\\X:a;P-1\\X:a;'), ('wrap', b'P-1\\X:abcdefghijk;'*16),
    ]
    # Signature line allocation, not an arbitrary TMATS attribute limit.
    for n in [2049, 2050, 2051]:
        samples.append((f'line-{n}', b'P-1\\X:'+b'a'*(n-7)+b';'))
    return samples


def flex_cases():
    cases = []
    for name, raw in seeds():
        for flags in range(16):
            for version in [0, 1]:
                cases.append({'id': f'raw-{name}-{version}-{flags}', 'mode': 'raw', 'input': raw.hex(),
                              'version': version, 'flags': flags, 'expected': expected('raw', raw, version, flags)})
    for name, raw in seeds():
        lines = prepare(raw)
        for flags in [0, 1, 2, 4, 8, 15]:
            cases.append({'id': f'direct-{name}-{flags}', 'mode': 'direct',
                          'input': [[a.hex(), b.hex()] for a, b in lines], 'version': 1, 'flags': flags,
                          'expected': expected('direct', lines, 1, flags)})
    for version in [-2147483648, -17, -1, 2, 2147483647]:
        for flags in [0, 15, 0x100, 0x10F, -1, -16]:
            raw = b'P-1\\X:a;G\\PN:b;'
            cases.append({'id': f'edge-{version}-{flags}', 'mode': 'raw', 'input': raw.hex(),
                          'version': version, 'flags': flags, 'expected': expected('raw', raw, version, flags)})
    return cases


def domains():
    # Hand-specified raw intervals, NOT discovered by a parser/substring scan.
    return [
        ('empty', b'', None, b''),
        ('absent', b'G\\PN:TEST;', None, b'G\\PN:TEST;'),
        ('first', b'G\\SHA:0;G\\PN:TEST;', (0, 8), b'G\\PN:TEST;'),
        ('middle', b'P-1\\X:A;G\\SHA:0;G\\PN:TEST;', (8, 16), b'P-1\\X:A;G\\PN:TEST;'),
        ('last', b'G\\PN:TEST;G\\SHA:0;', (10, 18), b'G\\PN:TEST;'),
        ('projected', b'\r\n g\\s\r\nha:0;\nG\\PN:TEST;', (3, 13), b'\r\n \nG\\PN:TEST;'),
        ('inside-value', b'COMMENT:G\\SHA:0;G\\PN:TEST;', None, b'COMMENT:G\\SHA:0;G\\PN:TEST;'),
        ('bad-value', b'G\\SHA:2-ABC;G\\PN:TEST;', (0, 12), b'G\\PN:TEST;'),
        ('outside-controls', b'COMMENT:a\tb;G\\SHA:0;\r\n', (12, 20), b'COMMENT:a\tb;\r\n'),
        ('raw-binary', b'\0A\x80\xff;G\\SHA:0;Z', (5, 13), b'\0A\x80\xff;Z'),
        ('whole-excluded', b'G\\SHA:0;', (0, 8), b''),
        ('padding-65', bytes(range(65)), None, bytes(range(65))),
    ]
