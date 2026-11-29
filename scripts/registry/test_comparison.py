"""Comparison-sheet oracles; no real PDF tool runs locally."""
import copy
import importlib.util
import json
from pathlib import Path
import struct
import unittest

ROOT = Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location('sheet', ROOT/'compare-sheet.py')
S = importlib.util.module_from_spec(spec)
spec.loader.exec_module(S)


def fixture():
    bbox=b'''<html xmlns="http://www.w3.org/1999/xhtml"><page>
<line xMin="154" yMin="115" yMax="126"><word>G\\PN</word></line>
<line xMin="483" yMin="114" yMax="125"><word>definition not in extracted row</word></line>
<line xMin="483" yMin="145" yMax="156"><word>omitted tail stays visible</word></line>
<line xMin="154" yMin="180" yMax="191"><word>G\\TA</word></line>
</page></html>'''
    spec={'pdf_page':1,'printed_page':'9-10','table':'9-2','body_y':[112,550],'columns':[40,150,225,480,752],'headings':[],'expected_codes':['G\\PN','G\\TA']}
    rows=[]
    for code,y in [('G\\PN',115),('G\\TA',180)]:
        rows.append({'code_name':code,'status':'source-only','table':'9-2','cells':{f:[[1,str(x),str(y),str(x+40),str(y+10),code if f=='code_name' else '<b>literal & source</b>']] for f,x in [('parameter',41),('code_name',154),('usage',229),('definition',483)]}})
    data=b''.join((json.dumps(row)+'\n').encode() for row in rows)
    provenance={'rows_sha256':S.sha(data),'bbox_sha256':S.sha(bbox),'pdf_sha256':'source-pdf','table_context':[]}
    # Header-only image fixture for metadata tests, not a usable PDF rendering.
    png=b'\x89PNG\r\n\x1a\n'+b'\x00'*8+struct.pack('>II',1584,1224)
    return bbox,{'pages':[spec]},data,provenance,{1:png}


class ComparisonTests(unittest.TestCase):
    def test_pdf_bands_are_not_clipped_to_extracted_cell_extents(self):
        bbox,config,_,_,_=fixture()
        bands=S.page_bands(bbox,config['pages'])
        self.assertEqual(bands['G\\PN'],[{'pdf_page':1,'printed_page':'9-10','box':[40,112,712,65.0]}])
        self.assertEqual(bands['G\\TA'][0]['box'],[40,177.0,712,373.0])

    def test_offline_sheet_keeps_all_rows_escaped_text_locations_and_pending_gate(self):
        bbox,config,rows,provenance,images=fixture()
        document,manifest=S.build(rows,provenance,bbox,config,images)
        text=document.decode()
        self.assertEqual(len(manifest['rows']),2)
        self.assertEqual(manifest['human_gate'],'pending_owner_record')
        self.assertEqual(text.count('class="row"'),2)
        self.assertIn('&lt;b&gt;literal &amp; source&lt;/b&gt;',text)
        self.assertNotIn('<b>literal & source</b>',text)
        self.assertIn('data:image/png;base64,',text)
        self.assertIn('PDF coordinates:',text)
        self.assertIn('textLength=',text)
        self.assertIn('Not reviewed',text)
        self.assertNotIn('fetch(',text)
        self.assertNotIn('runtime_ready:true',text)
        self.assertEqual(manifest['rows'][0]['row_sha256'],S.sha(rows.splitlines()[0]+b'\n'))

    def test_source_hash_missing_raster_and_wrong_resolution_refuse(self):
        bbox,config,rows,p,images=fixture()
        for field in ['rows_sha256','bbox_sha256']:
            wrong=copy.deepcopy(p);wrong[field]='wrong'
            with self.assertRaisesRegex(ValueError,'source hash mismatch'): S.build(rows,wrong,bbox,config,images)
        with self.assertRaisesRegex(ValueError,'missing/extra'): S.build(rows,p,bbox,config,{})
        with self.assertRaisesRegex(ValueError,'144-dpi'): S.build(rows,p,bbox,config,{1:b'not a raster'})

    def test_inventory_mismatch_refuses_and_partial_rows_are_labelled(self):
        bbox,c,rows,p,images=fixture()
        c['pages'][0]['expected_codes']=['G\\PN']
        with self.assertRaisesRegex(ValueError,'inventory mismatch'): S.build(rows,p,bbox,c,images)
        bbox,c,rows,p,images=fixture()
        parsed=[json.loads(line) for line in rows.splitlines()];parsed[0]['status']='out-of-scope'
        rows=b''.join((json.dumps(row)+'\n').encode() for row in parsed);p['rows_sha256']=S.sha(rows)
        document,_=S.build(rows,p,bbox,c,images)
        self.assertIn(b'Boundary/context fragment; completeness is not claimed',document)


if __name__=='__main__': unittest.main()
