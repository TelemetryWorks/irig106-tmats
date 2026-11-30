"""All-table aid oracles; no PDF tool invocation or human sign-off."""
import copy
import importlib.util
from pathlib import Path
import struct
import unittest
import zlib

ROOT=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('all_tables',ROOT/'all-tables.py')
A=importlib.util.module_from_spec(spec);spec.loader.exec_module(A)


def png(pixel,filter_type=0):
    # Two identical one-pixel rows. Explicit filter bytes are an independent oracle.
    if filter_type in (0,1): rows=bytes([filter_type])+pixel+bytes([filter_type])+pixel
    elif filter_type in (2,4): rows=bytes([filter_type])+pixel+bytes([filter_type])+b'\0\0\0'
    elif filter_type==3: rows=b'\3'+pixel+b'\3'+bytes(v-v//2 for v in pixel)
    else: raise ValueError()
    return b'\x89PNG\r\n\x1a\n'+A.chunk(b'IHDR',struct.pack('>IIBBBBB',1,2,8,2,0,0,0))+A.chunk(b'IDAT',zlib.compress(rows))+A.chunk(b'IEND',b'')


class AllTablesTests(unittest.TestCase):
    def test_all_five_filters_keep_gray_pixels_and_real_color(self):
        for f in range(5):
            packed,dims,mode=A.compress_png(png(b'\x7f\x7f\x7f',f))
            self.assertEqual(dims,[1,2]);self.assertIn('grayscale',mode)
            # Encoder may select None or Up; one-pixel reference reconstructs independently.
            pos=8;parts=[]
            while pos<len(packed):
                n=struct.unpack('>I',packed[pos:pos+4])[0]
                if packed[pos+4:pos+8]==b'IDAT':parts.append(packed[pos+8:pos+8+n])
                pos+=n+12
            raw=zlib.decompress(b''.join(parts))
            expected=[b'\0\x7f\0\x7f',b'\1\x7f\1\x7f',b'\2\x7f\2\0',b'\3\x7f\3\x40',b'\4\x7f\4\0']
            self.assertEqual(raw,expected[f])
            color=png(b'\x7f\x80\x7f',f)
            self.assertEqual(A.compress_png(color)[0],color)
        broken=bytearray(png(b'\0\0\0'));broken[-1]^=1
        with self.assertRaises(ValueError):A.compress_png(broken)

    def test_every_body_line_is_retained_in_cells_or_explicit_context(self):
        original_tables,original_context=A.TABLES,A.CONTEXT_PAGES
        A.TABLES=[('9-2',1,1,[40,150,225,480,752],1)];A.CONTEXT_PAGES=[]
        body=b'''<html xmlns="http://www.w3.org/1999/xhtml"><page width="792" height="612">
<line xMin="40" yMin="70" xMax="90" yMax="82"><word>Table 9-2.</word></line>
<line xMin="155" yMin="100" xMax="220" yMax="110"><word>Code Name</word></line>
<line xMin="155" yMin="120" xMax="190" yMax="132"><word>G\\PN</word></line>
<line xMin="41" yMin="120" xMax="100" yMax="132"><word>PROGRAM</word></line>
<line xMin="230" yMin="120" xMax="300" yMax="132"><word>Allowed</word></line>
<line xMin="485" yMin="120" xMax="600" yMax="132"><word>Name.</word></line>
<line xMin="155" yMin="134" xMax="210" yMax="146"><word>wrapped-code-tail</word></line>
<line xMin="41" yMin="160" xMax="700" yMax="172"><word>cross-cell context</word></line>
<line xMin="390" yMin="556" xMax="430" yMax="568"><word>9--5</word></line>
</page></html>'''
        # Synthetic single-word elements carry explicit source boxes too.
        fixture=A.ET.fromstring(body)
        for line in fixture.findall('.//x:line',A.NS):
            for word in line:
                word.attrib.update(line.attrib)
        body=A.ET.tostring(fixture)
        try:
            rows,pages=A.extract(body)
            self.assertEqual(len(rows),1)
            self.assertEqual(rows[0]['id'],'9-2:p1:y120')
            self.assertEqual([l[-1] for l in rows[0]['cells']['code_name']],['G\\PN','wrapped-code-tail'])
            self.assertEqual(pages['1']['context'][0][-1],'cross-cell context')
            self.assertEqual(rows[0]['bands'][0]['box'],[40,117,712,433])
            self.assertIn('pending',rows[0]['status'])
            A.TABLES=[('9-2',1,1,[40,150,225,480,752],2)]
            with self.assertRaises(ValueError):A.extract(body)
        finally:A.TABLES,A.CONTEXT_PAGES=original_tables,original_context



# Literal source oracles from the independent review of #157 ae24bea5.
# Original merged lines are retained verbatim in the coordinate fixture.
MERGED_STARTS = [
    (45, '303.014000', r'R-x\CGNM-n', [40,150,255,515,752]),
    (45, '361.234000', r'R-x\CGSN-n', [40,150,255,515,752]),
    (45, '463.144000', r'R-x\CGCN-n-m', [40,150,255,515,752]),
    (54, '228.494000', r'R-x\TK1-n', [40,150,255,515,752]),
    (55, '289.214000', r'R-x\TK3-n', [40,150,255,515,752]),
    (75, '439.474000', r'R-x\VBR-n', [40,150,255,515,752]),
    (96, '319.618000', r'M-x\SI\MN-', [40,140,220,462,752]),
    (108, '213.974000', r'P-d\MFW2-n', [40,150,250,480,752]),
    (108, '429.994000', r'P-d\ISF2-n', [40,150,250,480,752]),
    (109, '200.654000', r'P-d\IDC3-n', [40,150,250,480,752]),
    (123, '371.314000', r'D-x\FP-y-n-m-e', [40,145,240,485,752]),
    (143, '316.814000', r'S-d\MDT-i', [40,140,245,485,752]),
    (143, '404.194000', r'S-d\MDL-i', [40,140,245,485,752]),
    (167, '190.454000', r'C-d\BWT\N', [40,145,230,470,752]),
    (172, '361.954000', r'C-d\NPC', [40,145,230,470,752]),
    (173, '391.114000', r'C-d\DP-n', [40,145,230,470,752]),
    (174, '375.034000', r'C-d\PTM', [40,145,230,470,752]),
]

class MergedCodeCellTests(unittest.TestCase):
    def test_all_17_reviewed_merged_lines_split_into_their_own_code_cells(self):
        pages=A.ET.parse(ROOT/'fixtures/merged-code-lines.xml').findall('.//x:page',A.NS)
        self.assertEqual(len(pages),17)
        for page,(number,y,code,columns) in zip(pages,MERGED_STARTS):
            with self.subTest(code=code):
                line=page.find('x:line',A.NS)
                self.assertEqual(int(page.get('number')),number)
                self.assertEqual(line.get('yMin'),y)
                parts=A.split_line(line,number,columns)
                self.assertEqual([p[-1] for p in parts if columns[1]<=float(p[1])<columns[2]], [code])
                self.assertTrue(any(float(p[1])<columns[1] for p in parts))
                # Every original word survives exactly once and in original order.
                self.assertEqual(' '.join(p[-1] for p in parts), ' '.join(w.text or '' for w in line))
                if code==r'M-x\SI\MN-':
                    self.assertEqual(parts[-1][-1], 'Allowed when: M\\BB1 is not “PCM” or')
                if code==r'R-x\TK1-n':
                    self.assertEqual(parts[0][-1], 'TRACK NUMBER/')

    def test_hidden_code_word_cannot_be_ignored_as_context_or_a_continuation(self):
        line=A.ET.parse(ROOT/'fixtures/merged-code-lines.xml').find('.//x:line',A.NS)
        # A code-column word is an independent source witness, irrespective of
        # the parent line's xMin. An empty anchor inventory must fail closed.
        with self.assertRaisesRegex(ValueError,'unanchored code'):
            A.check_word_anchors([line],45,[40,150,255,515,752],[])

class MergedRowAssignmentTests(unittest.TestCase):
    def test_each_merged_start_owns_its_following_cells_not_the_preceding_card(self):
        pages=A.ET.parse(ROOT/'fixtures/merged-code-lines.xml').findall('.//x:page',A.NS)
        old_tables,old_context=A.TABLES,A.CONTEXT_PAGES
        try:
            A.CONTEXT_PAGES=[]
            for fixture,(_,_,code,columns) in zip(pages,MERGED_STARTS):
                with self.subTest(code=code):
                    A.TABLES=[('9-2',1,1,columns,3)]
                    page=A.ET.Element('{'+A.NS['x']+'}page',width='792',height='612')
                    def add(text,x,y,xmax):
                        attrs={'xMin':str(x),'yMin':str(y),'xMax':str(xmax),'yMax':str(y+10)}
                        line=A.ET.SubElement(page,'{'+A.NS['x']+'}line',attrs)
                        A.ET.SubElement(line,'{'+A.NS['x']+'}word',attrs).text=text
                    add('Table 9-2.',40,70,100)
                    add('Code Name',columns[1]+2,100,columns[2]-2)
                    add('9--5',390,556,430)
                    add('G\\PREVIOUS',columns[1]+2,120,columns[2]-2)
                    page.append(copy.deepcopy(fixture.find('x:line',A.NS)))
                    new_y=float(fixture.find('x:line',A.NS).get('yMin'))+20
                    add('new-row-usage',columns[2]+2,new_y,columns[3]-2)
                    add('new-row-definition',columns[3]+2,new_y,columns[4]-2)
                    add('G\\NEXT',columns[1]+2,530,columns[2]-2)
                    document=A.ET.Element('{'+A.NS['x']+'}html');document.append(page)
                    rows,metadata=A.extract(A.ET.tostring(document))
                    self.assertEqual([r['label'] for r in rows],['G\\PREVIOUS',code,'G\\NEXT'])
                    self.assertIn('new-row-usage',[l[-1] for l in rows[1]['cells']['usage']])
                    self.assertIn('new-row-definition',[l[-1] for l in rows[1]['cells']['definition']])
                    self.assertNotIn('new-row-definition',[l[-1] for l in rows[0]['cells']['definition']])
                    self.assertEqual(len(metadata['1']['code_word_starts']),3)
                    self.assertEqual(len(metadata['1']['merged_lines']),1)
        finally:
            A.TABLES,A.CONTEXT_PAGES=old_tables,old_context


class IndependentWordCoverageTests(unittest.TestCase):
    def test_two_start_words_cannot_be_swallowed_by_one_anchor(self):
        line=A.ET.fromstring(b'<line xMin="155" yMin="120" xMax="215" yMax="130"><word xMin="155" yMin="120" xMax="178" yMax="130">G\\PN</word><word xMin="185" yMin="120" xMax="215" yMax="130">G\\TA</word></line>')
        # An envelope containing both words does not mean each starts a row.
        with self.assertRaisesRegex(ValueError,'unanchored code'):
            A.check_word_anchors([line],1,[40,150,225,480,752],[A.record(line,1)])



class ColumnStraddlingWordTests(unittest.TestCase):
    def test_straddling_word_stays_context_without_swallowing_parameter_neighbor(self):
        old_tables,old_context=A.TABLES,A.CONTEXT_PAGES
        document=A.ET.fromstring(b'''<html xmlns="http://www.w3.org/1999/xhtml"><page width="792" height="612">
<line xMin="40" yMin="70" xMax="100" yMax="80"><word xMin="40" yMin="70" xMax="100" yMax="80">Table 9-2.</word></line>
<line xMin="155" yMin="100" xMax="220" yMax="110"><word xMin="155" yMin="100" xMax="220" yMax="110">Code Name</word></line>
<line xMin="155" yMin="120" xMax="190" yMax="130"><word xMin="155" yMin="120" xMax="190" yMax="130">G\\PN</word></line>
<line xMin="41" yMin="145" xMax="160" yMax="155"><word xMin="41" yMin="145" xMax="100" yMax="155">PARAMETER</word><word xMin="145" yMin="145" xMax="160" yMax="155">STRADDLE</word></line>
<line xMin="390" yMin="556" xMax="430" yMax="566"><word xMin="390" yMin="556" xMax="430" yMax="566">9--5</word></line>
</page></html>''')
        try:
            A.TABLES=[('9-2',1,1,[40,150,225,480,752],1)];A.CONTEXT_PAGES=[]
            rows,pages=A.extract(A.ET.tostring(document))
            self.assertEqual(len(rows),1)
            self.assertEqual(rows[0]['cells']['parameter'],[[1,'41','145','100','155','PARAMETER']])
            self.assertEqual(rows[0]['cells']['code_name'],[[1,'155','120','190','130',r'G\PN']])
            self.assertEqual(pages['1']['context'],[[1,'145','145','160','155','STRADDLE']])
            self.assertEqual(rows[0]['cells']['usage'],[])
            self.assertEqual(rows[0]['cells']['definition'],[])
            # The original merged line and both exact word boxes remain metadata.
            self.assertEqual(pages['1']['merged_lines'][0]['original'][-1],'PARAMETER STRADDLE')
            self.assertEqual([w[-1] for w in pages['1']['merged_lines'][0]['words']],['PARAMETER','STRADDLE'])
        finally:
            A.TABLES,A.CONTEXT_PAGES=old_tables,old_context

if __name__=='__main__':unittest.main()
