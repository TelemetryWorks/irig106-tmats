"""Standalone independent arithmetic traces; no reference/Rust/crate execution.

Generate only as an explicit maintenance step. Acceptance calls traces() and
compares read-only fixed data. Weighted residues are not the C iterative loop.
"""
import hashlib
import json
from pathlib import Path
from oracle import DATA, prepare, selected, REF


def traces():
    cases=json.loads((DATA/'flex.json').read_text())['cases']
    ids={f'raw-{name}-1-15' for name in ['simple','odd','even','high-bytes','wrap','duplicate','permutation-a','permutation-b','line-2049','line-2050','line-2051']}
    output=[]
    for c in cases:
        if c['id'] not in ids:
            continue
        lines=[]
        for pair in prepare(bytes.fromhex(c['input'])):
            raw=selected(pair,c['flags'])
            assert raw is not None
            words=[int.from_bytes(raw[i:i+2],'little') for i in range(0,len(raw),2)]
            # Coefficients give the total contribution of each word to sum2.
            weights=list(range(len(words),0,-1))
            sum1=sum(words)%65535
            sum2=sum(w*n for w,n in zip(words,weights))%65535
            lines.append({'bytes':raw.hex(),'words_le':words,'sum2_weights':weights,'sum1_mod65535':sum1,'sum2_mod65535':sum2,'value':(sum2<<16)|sum1})
        wide=sum(p['value'] for p in lines)
        assert wide%(1<<32)==c['expected']['signature']
        output.append({'id':c['id'],'lines':lines,'wide_line_sum':wide,'mod2_32':wide%(1<<32)})
    assert len(output)==len(ids)==11
    assert any(p['wide_line_sum']>=1<<32 for p in output)
    return {'reference':REF,'method':'mathematical weighted sums; no C/Rust invocation','cases':output}


if __name__=='__main__':
    out=DATA/'arithmetic-traces.json'
    manifest=DATA/'arithmetic-manifest.json'
    if out.exists() or manifest.exists():
        raise SystemExit('refuse to overwrite fixed arithmetic evidence')
    out.write_text(json.dumps(traces(),indent=2)+'\n')
    sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
    manifest.write_text(json.dumps({'schema':1,'artifact_sha256':sha(out),'generator_sha256':sha(Path(__file__)),'cases':11},indent=2)+'\n')
