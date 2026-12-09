"""Maintenance rustdoc-JSON graph fingerprint (same toolchain/features).

Normalizes compiler IDs, source spans, documentation and link IDs. This is
surface regression evidence, not a replacement for a semver review.
"""
from collections import Counter
import hashlib
import json
import sys


def surface(path):
    doc=json.load(open(path))
    index={str(k):v for k,v in doc['index'].items()}
    paths={str(k):'::'.join(v['path'])+'#'+v['kind'] for k,v in doc['paths'].items()}
    crate=lambda i:'self' if i==0 else doc['external_crates'][str(i)]['name']
    labels={k:paths.get(k,crate(v['crate_id'])+':'+str(v['name'])+':'+next(iter(v['inner']))) for k,v in index.items()}
    labels.update({k:v for k,v in paths.items() if k not in labels})
    def norm(v,key=''):
        if isinstance(v,dict):
            return {k:norm(x,k) for k,x in sorted(v.items()) if k not in {'span','docs','links'}}
        if isinstance(v,list):
            out=[labels[str(x)] if isinstance(x,int) and key in {'items','impls','implementations','fields','variants','tuple'} else norm(x,key) for x in v]
            return sorted(out,key=lambda x:json.dumps(x,sort_keys=True)) if key in {'impls','implementations'} else out
        if isinstance(v,int) and key in {'id','parent'}:
            return labels[str(v)]
        return crate(v) if key=='crate_id' else v
    # Fixed rounds make cyclic trait graphs deterministic, without depending on
    # iteration order or needing a stable fixed-point hash. Check all nodes,
    # all named paths AND the crate root, not only a few chosen public types.
    for _ in range(8):
        current={k:hashlib.sha256(json.dumps(norm(v),sort_keys=True).encode()).hexdigest() for k,v in index.items()}
        labels.update(current)
    named=sorted((paths[k],labels[k]) for k in paths if k in index)
    return {'entries':len(index),'graph':sorted(Counter(labels[k] for k in index).items()),'root':labels[str(doc['root'])],'named':named,'format':doc['format_version'],'target':doc['target']}


if __name__=='__main__':
    a,b=map(surface,sys.argv[1:])
    assert a==b,'rustdoc graph/path/signature/trait fingerprint differs'
    print(f"IDENTICAL: {a['entries']} rustdoc entries, {len(a['named'])} named paths, signatures and synthetic trait implementations")
