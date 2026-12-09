import copy
import json
import shutil
import tempfile
import unittest
from pathlib import Path
from unittest.mock import patch
from oracle import DATA, expected, fletcher, prepare, selected
from verify_vectors import verify
from qualify_reference import parse, main


class Qualification(unittest.TestCase):
    def test_complete_fixed_corpus_and_hashes(self):
        cases = verify()
        self.assertEqual(len(cases), 1094)
        self.assertEqual({c['flags'] for c in cases if c['version'] == 1 and c['mode'] == 'raw'}, set(range(16)))

    def test_changed_missing_empty_or_skipped_artifact_refuses(self):
        for name in ['domains.tsv', 'flex.json', 'SHA256ShortMsg.rsp', 'backend-provenance.json']:
            for fault in ['change', 'missing', 'empty']:
                with self.subTest(name=name, fault=fault), tempfile.TemporaryDirectory() as t:
                    target = Path(t)/'fixed'
                    shutil.copytree(DATA, target)
                    p = target/name
                    if fault == 'missing':
                        p.unlink()
                    else:
                        p.write_bytes(p.read_bytes()+b' ' if fault == 'change' else b'')
                    with self.assertRaises((AssertionError, FileNotFoundError, ValueError)):
                        verify(target)

    def test_wrong_reference_or_source_pin_refuses(self):
        for key in ['reference', 'reference_files', 'nist_sources', 'nist_member']:
            with self.subTest(key=key), tempfile.TemporaryDirectory() as t:
                target=Path(t)/'fixed'
                shutil.copytree(DATA,target)
                p=target/'manifest.json'
                m=json.loads(p.read_text())
                m[key] = 'wrong'
                p.write_text(json.dumps(m))
                with self.assertRaises((AssertionError, TypeError)):
                    verify(target)

    def test_malformed_wrong_status_or_missing_reference_output_refuses(self):
        ok = {'outcome':'Calculated','opcode':1,'signature':0,'lines':[]}
        self.assertEqual(parse(b'Calculated\t1\t0\t0\t0\n',ok),ok)
        for bad in [b'',b'Passed\t1\t0\t0\t0\n',b'Calculated\t1\t0\t1\t0\n',b'Calculated\t1\t0\t0\t1\n',b'Refused\tFailed\t1\n']:
            with self.subTest(bad=bad), self.assertRaises((AssertionError, ValueError)):
                parse(bad,ok)
        refused = expected('raw', b'', 2, 0)
        self.assertEqual(parse(b'Refused\tUnavailable\t25\n',refused),refused)
        for bad in [b'Refused\tFailed\t25\n', b'Refused\tUnavailable\t0\n',b'Refused\tUnavailable\t25\nextra\n', b'Refused\tUnavailable\t13\n']:
            with self.assertRaises(AssertionError):
                parse(bad,refused)

    def test_reference_execution_is_ci_only(self):
        with patch.dict('os.environ', {}, clear=True), self.assertRaisesRegex(SystemExit,'CI'):
            main()

    def test_math_and_selection_against_literal_vectors_without_integrity_shortcut(self):
        document=json.loads((DATA/'flex.json').read_text())
        for c in document['cases']:
            source=bytes.fromhex(c['input']) if c['mode']=='raw' else [(bytes.fromhex(a),bytes.fromhex(b)) for a,b in c['input']]
            self.assertEqual(expected(c['mode'],source,c['version'],c['flags']),c['expected'],c['id'])

    def test_hand_arithmetic_and_two_sided_filters(self):
        self.assertEqual(fletcher(bytes([1,2,3])), 0x04050204)
        self.assertEqual(fletcher(bytes([255,255])),0)
        self.assertEqual(prepare(b'P-1\\X:a\rb\nc;'),[(b'P-1\\X',b'abc')])
        self.assertEqual(prepare(b'\0P-1\\X:a;P-1\\Y:b;'),[])
        self.assertIsNone(selected((b'R-1\\MPOC4',b'x'),0))
        self.assertIsNotNone(selected((b'R-1\\DPOC4',b'x'),0))
        self.assertIsNotNone(selected((b'G\\PN',b'x'),8))
        self.assertIsNone(selected((b'G\\PN',b'x'),0))
        self.assertIsNone(selected((b'COMMENT',b'x'),15))
        self.assertEqual(expected('raw',b'',-1,0)['opcode'],15)
        self.assertEqual(expected('raw',b'',1,0x100)['opcode'],1)
        self.assertEqual(expected('raw',b'',2,0)['label'],'Unavailable')


if __name__ == '__main__':
    unittest.main()
