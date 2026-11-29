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


if __name__=='__main__':unittest.main()
