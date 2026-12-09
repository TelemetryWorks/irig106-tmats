#!/usr/bin/env python3
"""One-time independent fixtures. No crate import, Cargo, rustc, or kernel.

ONLY file/provenance hashes use hashlib. Expected digests come from two
external implementations. Run BEFORE a checksum kernel, never in acceptance.
"""
import argparse
import hashlib
import json
from pathlib import Path
import subprocess
import tarfile
import zipfile
import io
from datetime import datetime, timezone
from oracle import DATA, NIST, RSP_MEMBER, RSP_SHA, REF, PINS, domains, flex_cases


def sha(b):
    return hashlib.sha256(b).hexdigest()


def read_pinned(path, expected):
    b = Path(path).read_bytes()
    if sha(b) != expected:
        raise ValueError('source/provenance hash mismatch: '+str(path))
    return b


def digest(data):
    a = subprocess.run(['openssl', 'dgst', '-sha256', '-binary'], input=data, capture_output=True, check=True).stdout
    b = subprocess.run(['sha256sum'], input=data, capture_output=True, check=True).stdout.split()[0]
    if len(a) != 32 or a.hex().encode() != b:
        raise ValueError('independent digest backends disagree')
    return a.hex()


def backend_proof(args):
    # Published Debian build record: includes runtime libssl3, NOT the development
    # headers/static library. Match the official package AND installed executable;
    # ldd alone would not exclude a statically linked OpenSSL implementation.
    pkg = read_pinned(args.deb, 'ec8f090a14c684879dce251254d8d9ed0876d4480f750d5807ef04e5435e1c4d')
    build = read_pinned(args.buildinfo, '03a6ee4a619ae74913fbe1143dc567f3bf26fbcda6b0646916bad5d42cfb3cfc')
    control = read_pinned(args.control, '42296c00e34804dc32a1623f7eebbe4286c9d1cc7b0dbce8eac1fc29a45eecc0')
    if b'libssl-dev' in build or b'libssl-dev' in control or b'ec8f090a14c684879' not in build:
        raise ValueError('backend build provenance does not establish gnulib')
    tar = subprocess.check_output(['dpkg-deb', '--fsys-tarfile', str(args.deb)])
    with tarfile.open(fileobj=io.BytesIO(tar)) as t:
        binary = t.extractfile('./usr/bin/sha256sum').read()
    current = Path('/usr/bin/sha256sum').read_bytes()
    if binary != current or sha(binary) != 'd72f4681a531bd27e3deaed5cbe4b1df0f87a4d69b9c12d5772712321405d709':
        raise ValueError('generator requires the qualified coreutils binary')
    needed = subprocess.check_output(['readelf', '-d', '/usr/bin/sha256sum'], text=True)
    if any(x in needed.lower() for x in ['libcrypto', 'libssl']):
        raise ValueError('second oracle links OpenSSL')
    return {'openssl': subprocess.check_output(['openssl','version','-a'], text=True),
            'coreutils': subprocess.check_output(['sha256sum','--version'], text=True),
            'coreutils_binary_sha256': sha(binary), 'needed': needed,
            'backend_1': 'OpenSSL libcrypto', 'backend_2': 'GNU gnulib (Debian published build)',
            'package_url': 'https://deb.debian.org/debian/pool/main/c/coreutils/coreutils_9.1-1_arm64.deb',
            'package_sha256': sha(pkg),
            'buildinfo_url': 'https://buildinfos.debian.net/buildinfo-pool/c/coreutils/coreutils_9.1-1_arm64.buildinfo',
            'buildinfo_sha256': sha(build),
            'control_url': 'https://sources.debian.org/data/main/c/coreutils/9.1-1/debian/control',
            'control_sha256': sha(control),
            'limits': 'Published package/build provenance; no local reproducible build or PGP signature validation claimed.'}


def main():
    a = argparse.ArgumentParser()
    a.add_argument('--sources', type=Path, required=True)
    a.add_argument('--deb', type=Path, required=True)
    a.add_argument('--buildinfo', type=Path, required=True)
    a.add_argument('--control', type=Path, required=True)
    args = a.parse_args()
    if (DATA/'manifest.json').exists():
        raise ValueError('refuse to overwrite fixed artifacts; explicit reviewed regeneration required')
    proof = backend_proof(args)
    DATA.mkdir(parents=True, exist_ok=True)
    pins=[]
    for name,url,expected in NIST:
        b=read_pinned(args.sources/name,expected)
        pins.append({'name':name,'url':url,'sha256':expected,'retrieved_utc':'2026-12-08'})
    z=zipfile.ZipFile(args.sources/'shabytetestvectors.zip')
    rsp=z.read(RSP_MEMBER)
    if sha(rsp)!=RSP_SHA:
        raise ValueError('NIST archive member mismatch')
    (DATA/'SHA256ShortMsg.rsp').write_bytes(rsp)
    # All 65 published vectors cross-checked by BOTH external implementations.
    import re
    cases=re.findall(rb'Len = (\d+)\s+Msg = ([0-9a-fA-F]+)\s+MD = ([0-9a-fA-F]+)',rsp)
    if [int(n) for n,_,_ in cases]!=list(range(0,513,8)):
        raise ValueError('NIST case inventory changed')
    for n,msg,md in cases:
        raw=bytes.fromhex(msg.decode())[:int(n)//8]
        if digest(raw)!=md.decode().lower():
            raise ValueError('published NIST value disagrees')
    rows=['# id\tsource_hex\tomit_start\tomit_end\tpreimage_hex\tsha256']
    for name,source,omit,expected in domains():
        lo,hi=omit if omit is not None else (-1,-1)
        actual=source if omit is None else source[:lo]+source[hi:]
        if actual!=expected: raise ValueError('hand annotation inconsistent: '+name)
        rows.append('\t'.join([name,source.hex(),str(lo),str(hi),expected.hex(),digest(expected)]))
    (DATA/'domains.tsv').write_text('\n'.join(rows)+'\n')
    (DATA/'flex.json').write_text(json.dumps({'reference':REF,'cases':flex_cases()},indent=2)+'\n')
    (DATA/'backend-provenance.json').write_text(json.dumps(proof,indent=2)+'\n')
    names=['SHA256ShortMsg.rsp','domains.tsv','flex.json','backend-provenance.json']
    manifest={'schema':1,'generated_utc':datetime.now(timezone.utc).isoformat(),
              'generator_sha256':sha(Path(__file__).read_bytes()),
              'oracle_sha256':sha(Path(__file__).with_name('oracle.py').read_bytes()),
              'reference':REF,'reference_files':PINS,'nist_sources':pins,
              'nist_member':{'path':RSP_MEMBER,'sha256':RSP_SHA,'cases':65},
              'domain_cases':len(domains()),'flex_cases':len(flex_cases()),
              'files':{name:sha((DATA/name).read_bytes()) for name in names},
              'authority':'raw qualification only; no G\\SHA verification / registry activation'}
    (DATA/'manifest.json').write_text(json.dumps(manifest,indent=2)+'\n')
    print('fixed artifacts',manifest['domain_cases'],manifest['flex_cases'],'NIST',len(cases))

if __name__=='__main__':
    main()
