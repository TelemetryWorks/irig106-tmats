#!/usr/bin/env python3
"""Build an offline human comparison aid from CI-only PDF rasters and source rows.
No PDF tool invocation, source edit, interpretation or approval is performed.
"""
import argparse
import base64
import hashlib
import html
import json
from pathlib import Path
import struct
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parent
NS = {"x": "http://www.w3.org/1999/xhtml"}


def sha(data):
    return hashlib.sha256(data).hexdigest()


def esc(value):
    return html.escape(str(value), quote=True)


def page_bands(bbox, specs):
    """Independent image bands from original Code Name column anchors.

    Never crop to captured usage/definition extents: omissions must stay visible.
    Full-page images and table context are also included for boundary review.
    """
    pages = ET.fromstring(bbox).findall(".//x:page", NS)
    bands, current, previous_table = {}, None, None
    for spec in specs:
        if spec["table"] != previous_table:
            current, previous_table = None, spec["table"]
        number = spec["pdf_page"]
        lines = pages[number - 1].findall(".//x:line", NS)
        body = [line for line in lines if spec["body_y"][0] <= float(line.get("yMin")) < spec["body_y"][1]]
        anchors = sorted((float(line.get("yMin")), " ".join(w.text or "" for w in line)) for line in body
                         if spec["columns"][1] <= float(line.get("xMin")) < spec["columns"][2])
        if sorted(code for _, code in anchors) != sorted(spec["expected_codes"]):
            raise ValueError("comparison Code Name inventory mismatch")
        segments = []
        if current and anchors:
            segments.append((current, spec["body_y"][0], anchors[0][0] - 3))
        for i, (top, code) in enumerate(anchors):
            if code in bands:
                raise ValueError("duplicate comparison code anchor")
            bands[code] = []
            bottom = anchors[i + 1][0] - 3 if i + 1 < len(anchors) else spec["body_y"][1]
            segments.append((code, max(spec["body_y"][0], top - 3), bottom))
            current = code
        for code, top, bottom in segments:
            # For the last row on a page, trim only from the ORIGINAL page text,
            # not the extracted cells. A full-page link remains alongside it.
            visible = [float(line.get("yMax")) for line in body if top <= float(line.get("yMin")) < bottom
                       and [line.get("yMin"), " ".join(w.text or "" for w in line)] not in spec["headings"]]
            if not visible:
                continue
            if bottom == spec["body_y"][1]:
                bottom = min(bottom, max(visible) + 4)
            if not top < bottom:
                raise ValueError("invalid comparison band")
            bands[code].append({"pdf_page": number, "printed_page": spec["printed_page"],
                                "box": [spec["columns"][0], top, spec["columns"][-1] - spec["columns"][0], bottom - top]})
    if any(not values for values in bands.values()):
        raise ValueError("empty PDF comparison band")
    return bands


def image_svg(page, box, label):
    return (f'<svg role="img" aria-label="{esc(label)}" viewBox="'+" ".join(map(str, box))+f'"><use href="#pdf-{page}"/></svg>')


def text_cell(lines, bounds, top, height):
    if not lines:
        return '<p class="empty">No extracted lines on this page.</p>'
    x0, x1 = bounds
    texts = []
    for line in lines:
        _, left, y0, right, y1, text = line
        if not top <= float(y0) < top + height:
            raise ValueError("extracted line lies outside independent image band")
        if not x0 <= float(left) < float(right) <= x1:
            raise ValueError("extracted line outside source column")
        width = float(right) - float(left)
        if width <= 0:
            raise ValueError("invalid extracted text width")
        texts.append(f'<text x="{esc(left)}" y="{float(y1)-2}" font-size="12" textLength="{width}" lengthAdjust="spacingAndGlyphs"><title>PDF coordinates: {esc(line[1:5])}</title>{esc(text)}</text>')
    return '<svg class="extracted" viewBox="'+f'{x0} {top} {x1-x0} {height}'+'" aria-label="Extracted text at retained line coordinates">'+"".join(texts)+'</svg>'


def build(rows_bytes, provenance, bbox, config, images):
    if sha(rows_bytes) != provenance["rows_sha256"] or sha(bbox) != provenance["bbox_sha256"]:
        raise ValueError("comparison source hash mismatch")
    rows = [json.loads(line) for line in rows_bytes.splitlines()]
    bands = page_bands(bbox, config["pages"])
    if len(rows) != len(bands) or {row["code_name"] for row in rows} != set(bands):
        raise ValueError("comparison rows/anchors mismatch")
    page_specs = {s["pdf_page"]: s for s in config["pages"]}
    definitions, image_hashes = [], {}
    for number, data in sorted(images.items()):
        if data[:8] != b'\x89PNG\r\n\x1a\n' or struct.unpack('>II',data[16:24]) != (1584,1224):
            raise ValueError("comparison raster must be a complete 144-dpi page")
        image_hashes[str(number)] = sha(data)
        definitions.append(f'<image id="pdf-{number}" width="792" height="612" href="data:image/png;base64,{base64.b64encode(data).decode()}"/>')
    if set(images) != set(page_specs):
        raise ValueError("missing/extra comparison page image")
    cards, row_manifest = [], []
    for ordinal, (row, original_line) in enumerate(zip(rows, rows_bytes.splitlines()), 1):
        code = row["code_name"]
        row_manifest.append({"ordinal": ordinal, "code_name": code, "row_sha256": sha(original_line+b'\n'), "bands": bands[code]})
        pieces = [f'<section class="row" id="row-{ordinal}" data-code="{esc(code)}"><h2>{ordinal}. {esc(code)} <small>{esc(row["status"])}</small></h2>',
                  '<p>Table '+esc(row["table"])+'. '+('Boundary/context fragment; completeness is not claimed. ' if row["status"] == "out-of-scope" else '')+'Check all four cells and continuation pages.</p>']
        for band in bands[code]:
            page = band["pdf_page"]; x, top, width, height = band["box"]
            pieces.append(f'<h3>Printed p. {esc(band["printed_page"])} · PDF page {page} · <a href="#page-{page}">Full page and boundaries</a></h3><div class="pair"><div><h4>Rendered PDF: parameter · code · usage · definition</h4>'+image_svg(page,band["box"],f'{code}, PDF page {page}')+'</div><div><h4>Extracted row text (not PDF rendering)</h4><div class="labels">')
            for field in ["parameter","code_name"]:
                lines = [line[-1] for line in row["cells"][field] if line[0] == page]
                pieces.append('<div><b>'+esc(field)+'</b><pre>'+esc('\n'.join(lines) or 'No lines on this page.')+'</pre></div>')
            pieces.append('</div><div class="cells">')
            columns = page_specs[page]["columns"]
            for field, bounds in [("usage", columns[2:4]),("definition",columns[3:5])]:
                lines = [line for line in row["cells"][field] if line[0] == page]
                pieces.append('<div><b>'+field+'</b>'+text_cell(lines,bounds,top,height)+'</div>')
            pieces.append('</div>')
            context = [line for line in provenance["table_context"] if line[0] == page and top <= float(line[2]) < top + height]
            if context:
                pieces.append('<aside><b>Table context in this image band, not a cell:</b><pre>'+esc('\n'.join(line[-1] for line in context))+'</pre></aside>')
            pieces.append('</div></div>')
        pieces.append('<div class="review"><label>Comparison <select><option value="not-reviewed">Not reviewed</option><option value="compared">Compared — no discrepancy</option><option value="correction-needed">Needs correction</option></select></label><label>Notes <textarea rows="2" placeholder="Cell, page and discrepancy"></textarea></label></div></section>')
        cards.append(''.join(pieces))
    manifest = {"format":1,"pdf_sha256":provenance["pdf_sha256"],"rows_sha256":provenance["rows_sha256"],"bbox_sha256":provenance["bbox_sha256"],"image_sha256":image_hashes,"generator_sha256":sha(Path(__file__).read_bytes()),"human_gate":"pending_owner_record","rows":row_manifest}
    metadata = json.dumps(manifest,ensure_ascii=True).replace('<','\\u003c')
    full_pages = ''.join(f'<details id="page-{n}"><summary>Full PDF page {n} — printed {esc(page_specs[n]["printed_page"])}</summary>'+image_svg(n,[0,0,792,612],f'Full PDF page {n}')+'</details>' for n in sorted(images))
    # Full-page destinations open automatically when reached via an in-page link.
    document = '''<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width"><title>G / P D-F — human cell comparison</title><style>
body{margin:0;background:#f4f5f7;color:#17212b;font:16px system-ui,sans-serif}header,main{max-width:1800px;margin:auto;padding:24px}header{background:#fff;border-bottom:3px solid #335b88}h1{margin:0 0 12px}h2{font-size:22px}h3,h4{font-size:14px}small{font-weight:400;color:#556}pre{white-space:pre-wrap;font:14px/1.5 monospace;margin:6px 0}.notice{padding:14px;background:#fff4d8;border-left:4px solid #bd7f11}.toolbar{display:flex;gap:18px;align-items:center;flex-wrap:wrap;margin:18px 0}input,select,textarea,button{font:inherit;padding:7px;border:1px solid #aab5c0;border-radius:4px}button{background:#234e78;color:#fff;cursor:pointer}.row{padding:20px;margin:0 0 24px;background:#fff;border:1px solid #d8dfe6;border-radius:8px;break-inside:avoid}.pair{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:24px}.labels,.cells{display:grid;grid-template-columns:minmax(0,1fr) minmax(0,1fr);gap:14px}.cells>div{min-width:0}.labels pre{overflow-wrap:anywhere}svg{display:block;width:100%;height:auto;background:#fff}.extracted text{white-space:pre}.extracted{font-family:"Times New Roman",serif;overflow:visible}aside{font-size:13px;background:#f0f4f8;padding:8px;margin-top:12px}.review{border-top:1px solid #ddd;margin-top:18px;padding-top:14px;display:grid;grid-template-columns:300px 1fr;gap:20px}.review label{display:grid;gap:5px}.empty{font-size:13px;color:#666}details{margin:12px 0}details svg{max-width:1400px}.hash{overflow-wrap:anywhere;font:12px monospace}a{color:#205b91}@media(max-width:1000px){.pair{grid-template-columns:1fr}.review{grid-template-columns:1fr}}@media print{.toolbar,.review{display:none}header,main{padding:6px}.row{break-before:page}.pair{grid-template-columns:1fr 1fr}details{display:none}}
</style><header><h1>G / P D-F — human cell comparison</h1><p class="notice"><b>Human comparison is pending. All rows remain inactive.</b> This sheet is an aid, not approval. Review marks never activate rows or change source files. Save your review JSON before closing; marks are not automatically saved.</p>
<p>Compare the rendered PDF row on the left with all four extracted cells on the right. Usage/definition text preserves line x/y placement, including enumeration columns; it is not a parsed enumeration. Hover a text line for exact coordinates. Use full-page links to check borders, notes and omissions. Three out-of-scope records are boundary fragments, not complete definitions.</p><div class="toolbar"><label>Reviewer <input id="reviewer" placeholder="Human reviewer name"></label><label>Date <input id="date" type="date"></label><label>Find code <input id="filter" placeholder="G\\PN or P-d\\D1"></label><button id="export">Save review JSON</button><output id="progress"></output></div><p class="hash">PDF SHA-256: '''+esc(provenance['pdf_sha256'])+'<br>Rows SHA-256: '+esc(provenance['rows_sha256'])+'''</p></header><svg width="0" height="0" style="position:absolute;width:0;height:0;overflow:hidden;pointer-events:none" aria-hidden="true"><defs>'''+''.join(definitions)+'''</defs></svg><main>'''+''.join(cards)+'<h2>Full source pages</h2>'+full_pages+'''</main><script>
const metadata='''+metadata+''';
const rows=[...document.querySelectorAll('section.row')];
function reviewData(){return {...metadata,reviewer:document.querySelector('#reviewer').value,date:document.querySelector('#date').value,human_gate:'pending_owner_record',rows:metadata.rows.map((row,i)=>({...row,comparison:rows[i].querySelector('select').value,notes:rows[i].querySelector('textarea').value}))};}
function progress(){const compared=rows.filter(r=>r.querySelector('select').value==='compared').length;const corrections=rows.filter(r=>r.querySelector('select').value==='correction-needed').length;document.querySelector('#progress').textContent=`${compared}/${rows.length} compared; ${corrections} need correction. Gate pending.`;}
document.querySelectorAll('select').forEach(s=>s.addEventListener('change',progress));progress();
document.querySelector('#filter').addEventListener('input',e=>{const q=e.target.value.toLowerCase();rows.forEach(r=>r.hidden=!r.dataset.code.toLowerCase().includes(q));});
document.querySelector('#export').addEventListener('click',()=>{const url=URL.createObjectURL(new Blob([JSON.stringify(reviewData(),null,2)],{type:'application/json'}));const a=document.createElement('a');a.href=url;a.download='registry-cell-review.json';a.click();setTimeout(()=>URL.revokeObjectURL(url),1000);});
function openPage(){const target=document.getElementById(location.hash.slice(1));if(target&&target.tagName==='DETAILS')target.open=true;}window.addEventListener('hashchange',openPage);openPage();
</script></html>'''
    return document.encode('utf-8'), manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--source',type=Path,required=True)
    parser.add_argument('--evidence',type=Path,required=True)
    parser.add_argument('--output',type=Path,required=True)
    args = parser.parse_args()
    config = json.loads((ROOT/'scope.json').read_text())
    provenance = json.loads((args.source/'g-p-df.provenance.json').read_text())
    if sha((ROOT/'scope.json').read_bytes()) != provenance['scope_sha256']:
        raise ValueError('comparison scope hash mismatch')
    images = {}
    for spec in config['pages']:
        number = spec['pdf_page']; prefix = 'G' if spec['table']=='9-2' else 'P-DF'
        images[number]=(args.evidence/f'{prefix}-{number:03}.png').read_bytes()
    document, manifest = build((args.source/'g-p-df.rows.jsonl').read_bytes(),provenance,(args.evidence/'Chapter9.bbox.html').read_bytes(),config,images)
    args.output.mkdir(parents=True,exist_ok=True)
    (args.output/'comparison-sheet.html').write_bytes(document)
    manifest['html_sha256']=sha(document)
    (args.output/'comparison-manifest.json').write_text(json.dumps(manifest,indent=2,sort_keys=True)+'\n')
    print(f'comparison sheet: {len(manifest["rows"])} rows; human gate pending')


if __name__=='__main__':
    main()
