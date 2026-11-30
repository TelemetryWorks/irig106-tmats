#!/usr/bin/env python3
"""Single inactive all-table comparison aid from pinned CI evidence; stdlib only.
No PDF invocation locally, row patching, vocabulary interpretation or activation.
"""
import argparse
import base64
import hashlib
import html
import importlib.util
import json
from pathlib import Path
import re
import struct
import xml.etree.ElementTree as ET
import zlib

ROOT = Path(__file__).resolve().parent
NS = {'x': 'http://www.w3.org/1999/xhtml'}
# Source geometry, not row content. Printed page = PDF page - 6.
TABLES = [
    ('9-2',16,19,[40,150,225,480,752],25),
    ('9-3',22,26,[40,150,230,480,752],34),
    ('9-4',36,90,[40,150,255,515,752],291),
    ('9-5',93,97,[40,140,220,462,752],21),
    ('9-6',101,118,[40,150,250,480,752],90),
    ('9-7',121,127,[40,145,240,485,752],36),
    ('9-8',130,140,[40,140,240,498,752],58),
    ('9-9',143,148,[40,140,245,485,752],34),
    ('9-10',152,160,[40,145,240,485,752],63),
    ('9-11',164,176,[40,145,230,470,752],79),
]
CONTEXT_PAGES = [177,178]
FIELDS = ['parameter','code_name','usage','definition']

def sha(data):
    return hashlib.sha256(data).hexdigest()

def canonical(obj):
    return (json.dumps(obj,ensure_ascii=True,sort_keys=True,separators=(',',':'))+'\n').encode()

def lines(page, number):
    return [[number]+[l.get(k) for k in ('xMin','yMin','xMax','yMax')]+[' '.join(w.text or '' for w in l)]
            for l in page.findall('.//x:line',NS)]

START = re.compile(r'^[GTRMPDBSQC](?:\s*-|\\)')


def record(element, number):
    return [number]+[element.get(k) for k in ('xMin','yMin','xMax','yMax')]+[
        ' '.join(w.text or '' for w in element) if list(element) else element.text or '']


def column(item, columns):
    return next((i for i in range(4) if columns[i]<=float(item[1])<columns[i+1]
                 and float(item[3])<=columns[i+1]),None)


def split_line(line, number, columns):
    """Partition original words into consecutive cell fragments, never row content.

    Preserve unchanged single-cell line coordinates for batch-1 correspondence.
    A cross-column word remains context; no invented word splitting or reflow.
    """
    original=record(line,number)
    groups=[]
    for word in line:
        item=record(word,number)
        cell=column(item,columns)
        if groups and groups[-1][0]==cell:
            groups[-1][1].append(item)
        else:
            groups.append((cell,[item]))
    if len(groups)==1 and column(original,columns)==groups[0][0]:
        return [original]
    fragments=[]
    for _,items in groups:
        coords=[min(items,key=lambda r:float(r[1]))[1],min(items,key=lambda r:float(r[2]))[2],
                max(items,key=lambda r:float(r[3]))[3],max(items,key=lambda r:float(r[4]))[4]]
        fragments.append([number]+coords+[' '.join(r[-1] for r in items)])
    return fragments


def check_word_anchors(body_lines, number, columns, anchors):
    """Independent word-level coverage guard: a start cannot disappear as context.

    Counts are not the only completeness guard. Each code-region start WORD must
    belong to exactly one anchor fragment, even if its parent line starts in the
    parameter column. Wrapped suffixes contain no start word and stay attached.
    """
    starts=[]; used=set()
    for line in body_lines:
        for word in line:
            item=record(word,number)
            if column(item,columns)!=1 or not START.match(item[-1]):
                continue
            owners=[i for i,a in enumerate(anchors) if float(a[1])==float(item[1])
                    and a[-1].split(' ',1)[0]==item[-1] and float(a[3])>=float(item[3])
                    and float(a[2])<=float(item[2]) and float(a[4])>=float(item[4])]
            if len(owners)!=1 or owners[0] in used:
                raise ValueError(f'unanchored code word: page {number}: {item}')
            used.add(owners[0])
            starts.append(item)
    return starts


def extract(bbox):
    """Split at original WORD/cell boundaries before anchoring or assigning rows.

    Preserve every body fragment plus original merged lines and word coordinates.
    Wraps are not repaired; unassigned/cross-cell words remain explicit context.
    """
    pages = ET.fromstring(bbox).findall('.//x:page',NS)
    rows, page_data = [], {}
    known_context = {p['pdf_page']: p['headings'] for p in json.loads((ROOT/'scope.json').read_text())['pages']}
    for table, first, last, columns, expected in TABLES:
        current = None
        count = 0
        for number in range(first,last+1):
            page = pages[number-1]
            all_lines = lines(page,number)
            if not any(r[-1]=='Table '+table+'.' and float(r[2])<100 for r in all_lines):
                raise ValueError('table identity mismatch')
            if not any(r[-1]=='9-'+str(number-6) and 550<=float(r[2])<567 for r in all_lines):
                raise ValueError('printed page identity mismatch')
            headers=[r for r in all_lines if r[-1]=='Code Name' and float(r[2])<120]
            if len(headers)!=1:
                raise ValueError('missing/ambiguous code header')
            top=float(headers[0][4])+1
            body_lines=[l for l in page.findall('.//x:line',NS) if top<=float(l.get('yMin'))<550]
            body=[]; configured_context=[]; merged=[]
            for line in body_lines:
                original=record(line,number)
                if [original[2],original[-1]] in known_context.get(number,[]):
                    configured_context.append(original)
                    continue
                fragments=split_line(line,number,columns)
                body.extend(fragments)
                if fragments!=[original]:
                    merged.append({'original':original,'fragments':fragments,
                                   'words':[record(w,number) for w in line]})
            anchors=sorted([r for r in body if column(r,columns)==1
                            and START.match(r[-1])],key=lambda r:float(r[2]))
            code_words=check_word_anchors(body_lines,number,columns,anchors)
            if len({r[2] for r in anchors})!=len(anchors):
                raise ValueError('ambiguous row boundary')
            specs=[]
            if current is not None:
                specs.append((current,top,float(anchors[0][2])-3 if anchors else 550))
            for i,anchor in enumerate(anchors):
                count+=1
                current={'id':f'{table}:p{number}:y{anchor[2]}', 'table':table,
                         'label':anchor[-1], 'status':'inactive; human comparison pending',
                         'cells':{f:[] for f in FIELDS},'bands':[]}
                rows.append(current)
                specs.append((current,max(top,float(anchor[2])-3),
                              float(anchors[i+1][2])-3 if i+1<len(anchors) else 550))
            context=list(configured_context)
            for row,y0,y1 in specs:
                if y1<=y0: continue
                covered=[r for r in body if y0<=float(r[2])<y1]
                if not covered: continue
                row['bands'].append({'page':number,'box':[columns[0],y0,columns[-1]-columns[0],y1-y0], 'columns':columns})
                for r in covered:
                    col=next((i for i in range(4) if columns[i]<=float(r[1])<columns[i+1]
                              and float(r[3])<=columns[i+1]),None)
                    if col is None: context.append(r)
                    else: row['cells'][FIELDS[col]].append(r)
            # Every body line must be in exactly one row cell or explicit context.
            assigned=[r for row,_,_ in specs for cell in row['cells'].values() for r in cell if r[0]==number]
            for r in body:
                if r not in assigned and r not in context: context.append(r)
            if len(assigned)+len(context)!=len(body)+len(configured_context):
                raise ValueError('duplicate/lost body line')
            page_data[str(number)]={'width':float(page.get('width')),'height':float(page.get('height')),
                                    'context':context, 'table':table, 'merged_lines':merged,
                                    'code_word_starts':code_words}
        if count!=expected:
            raise ValueError(f'{table}: row inventory drift: {count} != {expected}')
    for number in CONTEXT_PAGES:
        page=pages[number-1]
        body=[r for r in lines(page,number) if 60<=float(r[2])<730]
        rows.append({'id':f'context:p{number}', 'table':'H/V/X context','label':f'H/V/X source context, printed 9-{number-6}',
                     'status':'context only; no private vocabulary inferred','cells':{'context':body},
                     'bands':[{'page':number,'box':[60,60,500,670]}]})
        page_data[str(number)]={'width':float(page.get('width')),'height':float(page.get('height')),'context':[], 'table':'H/V/X context'}
    return rows,page_data


def chunk(kind,data):
    return struct.pack('>I',len(data))+kind+data+struct.pack('>I',zlib.crc32(kind+data)&0xffffffff)


def compress_png(data):
    """Lossless grayscale ONLY when every R=G=B. Otherwise preserve original PNG.
    Validate CRC/filter/size; retain equal channel residuals and filters unchanged.
    Metadata is not evidence; manifest retains original and compressed file hashes.
    """
    if data[:8]!=b'\x89PNG\r\n\x1a\n': raise ValueError('not PNG')
    pos=8; payload=[]; header=None
    while pos<len(data):
        n=struct.unpack('>I',data[pos:pos+4])[0]; kind=data[pos+4:pos+8]; value=data[pos+8:pos+8+n]
        if len(value)!=n or zlib.crc32(kind+value)&0xffffffff!=struct.unpack('>I',data[pos+8+n:pos+12+n])[0]:
            raise ValueError('PNG CRC/length mismatch')
        if kind==b'IHDR': header=struct.unpack('>IIBBBBB',value)
        if kind==b'IDAT': payload.append(value)
        pos+=n+12
    if pos!=len(data) or header is None: raise ValueError('invalid PNG')
    w,h,depth,color,method,filt,interlace=header
    if (depth,color,method,filt,interlace)!=(8,2,0,0,0): raise ValueError('unexpected raster encoding')
    decoded=zlib.decompress(b''.join(payload)); stride=w*3
    if len(decoded)!=(stride+1)*h: raise ValueError('PNG pixel length mismatch')
    gray=bytearray()
    for y in range(h):
        off=y*(stride+1); filter_type=decoded[off]; row=decoded[off+1:off+1+stride]
        if filter_type>4: raise ValueError('unknown PNG filter')
        # Induction over rows/pixels: equal channel residuals and equal
        # initial/preceding channel samples give equal reconstructions for all
        # five PNG predictors. BPP 3 RGB -> BPP 1 gray keeps the SAME filter.
        # A color residual proves this lossless conversion is unavailable.
        if not row[0::3]==row[1::3]==row[2::3]:
            return data, [w,h], 'original RGB (color retained)'
        gray.append(filter_type); gray.extend(row[0::3])
    prefix=b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('>IIBBBBB',w,h,8,0,0,0,0))
    return prefix+chunk(b'IDAT',zlib.compress(gray,9))+chunk(b'IEND',b''), [w,h], 'lossless grayscale; all R=G=B'


def build(evidence, output, check=False):
    cfg=json.loads((ROOT/'scope.json').read_text())
    spec=importlib.util.spec_from_file_location('extractor',ROOT/'extract-source.py')
    extractor=importlib.util.module_from_spec(spec);spec.loader.exec_module(extractor)
    extractor.validate_pins(cfg);extractor.verify_tool((evidence/'tool.txt').read_text(),cfg)
    pdf=(evidence/'Chapter9.pdf').read_bytes();bbox=(evidence/'Chapter9.bbox.html').read_bytes();raw=(evidence/'Chapter9.raw.txt').read_bytes()
    if sha(pdf)!=cfg['pdf_sha256']: raise ValueError('PDF identity mismatch')
    rows,pages=extract(bbox)
    image_data={};image_manifest={}
    for number,page in pages.items():
        original=(evidence/f'All-{int(number):03}.png').read_bytes()
        packed,dims,mode=compress_png(original)
        if dims!=[int(page['width']*2),int(page['height']*2)]: raise ValueError('raster geometry mismatch')
        image_data[number]=base64.b64encode(packed).decode()
        image_manifest[number]={'original_sha256':sha(original),'packed_sha256':sha(packed),'bytes':len(packed),'mode':mode}
        print('compressed page',number,len(packed),flush=True)
    row_bytes=b''.join(canonical(r) for r in rows)
    baseline=(ROOT.parent.parent/'registry/source/g-p-df.rows.jsonl').read_bytes()
    by_label={r['label']:r for r in rows}
    bridge=[]
    for line in baseline.splitlines():
        old=json.loads(line);new=by_label[old['code_name']]
        sort=lambda v:sorted(v,key=lambda l:(l[0],float(l[2]),float(l[1])))
        equal=all(sort(new['cells'][k])==sort(old['cells'][k]) for k in old['cells'])
        if old['status']=='source-only' and not equal:
            raise ValueError('batch-1 selected cell drift: '+old['code_name'])
        bridge.append({'code_name':old['code_name'],'batch1_row_sha256':sha(line+b'\n'),
                       'unified_row_id':new['id'],'cell_relation':'identical' if equal else 'expanded boundary row'})
    manifest={'format':1,'pdf_sha256':sha(pdf),'bbox_sha256':sha(bbox),'raw_sha256':sha(raw),
              'rows_sha256':sha(row_bytes),'batch1_rows_sha256':sha(baseline),'batch1_correspondence':bridge,
              'scope_sha256':sha((ROOT/'scope.json').read_bytes()),
              'source_driver_sha256':sha((ROOT/'extract-source.py').read_bytes()),
              'tool_script_sha256':sha((ROOT/'tool.sh').read_bytes()),
              'dockerfile_sha256':sha((ROOT/'Dockerfile').read_bytes()),'generator_sha256':sha(Path(__file__).read_bytes()),
              'ui_sha256':sha((ROOT/'all-tables-ui.html').read_bytes()),
              'container':cfg['container_base'],'snapshot':cfg['snapshot'],'package':cfg['package'],'tool_version':cfg['version'],
              'tool_binary':(evidence/'tool-binary.txt').read_text().strip(),
              'raster_tool_binary':(evidence/'raster-tool-binary.txt').read_text().strip(),
              'packages_sha256':sha((evidence/'packages.txt').read_bytes()),
              'raster_command':['pdftoppm','-f','16','-l','178','-r','144','-png','/input/Chapter9.pdf','/output/All'],
              'locale':'C','page_count':len(pages),'table_counts':{t:sum(r['table']==t for r in rows) for t,*_ in TABLES},
              'row_count':len(rows),'images':image_manifest,'rows':[{'id':r['id'],'row_sha256':sha(canonical(r))} for r in rows],
              'human_gate':'pending_owner_record','runtime_ready':False}
    manifest_bytes=canonical(manifest)
    payload={'rows':rows,'pages':pages,'images':image_data,'manifest':manifest,'manifest_sha256':sha(manifest_bytes)}
    data=json.dumps(payload,ensure_ascii=True,separators=(',',':')).replace('<','\\u003c')
    ui=(ROOT/'all-tables-ui.html').read_text()
    if ui.count('/*PAYLOAD*/')!=1: raise ValueError('payload marker mismatch')
    document=ui.replace('/*PAYLOAD*/',data).encode()
    # Owner doc B (2026-11-29), ADR-0040: preserve the measured 27.6 MB in Git.
    # The former 25 MB stop is superseded for this single comparison document.
    outputs={'comparison.html':document,'comparison-manifest.json':manifest_bytes,'comparison.rows.jsonl':row_bytes,
             'comparison-hashes.json':canonical({'html_sha256':sha(document),'manifest_sha256':sha(manifest_bytes),'rows_sha256':sha(row_bytes)})}
    output.mkdir(parents=True,exist_ok=True)
    for name,content in outputs.items():
        if check:
            if (output/name).read_bytes()!=content: raise ValueError('all-tables drift: '+name)
        else: (output/name).write_bytes(content)
    print(json.dumps({'rows':len(rows),'table_rows':len(rows)-2,'pages':len(pages),'html_bytes':len(document),'html_sha256':sha(document),'human_gate':'pending'}))

if __name__=='__main__':
    p=argparse.ArgumentParser(description=__doc__);p.add_argument('--evidence',type=Path,required=True);p.add_argument('--output',type=Path,required=True);p.add_argument('--check',action='store_true');a=p.parse_args()
    build(a.evidence,a.output,a.check)
