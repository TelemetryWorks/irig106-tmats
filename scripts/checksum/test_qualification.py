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


class ReferenceInputs(unittest.TestCase):
    def fixture(self, root):
        import hashlib
        from oracle import PINS
        checkout = root/'upstream'
        pins = {}
        for name in PINS:
            path = checkout/name
            path.parent.mkdir(parents=True, exist_ok=True)
            content = ('synthetic pin test only: '+name).encode()
            path.write_bytes(content)
            pins[name] = hashlib.sha256(content).hexdigest()
        wrapper = root/'wrapper.c'
        wrapper.write_text('synthetic dependency test; never compiled')
        deps = root/'output.d'
        paths = [checkout/name for name in pins] + [wrapper]
        deps.write_text('output: '+' '.join(map(str, paths))+'\n')
        return checkout, wrapper, deps, pins

    def test_every_upstream_pin_is_checked_before_the_compiler(self):
        from qualify_reference import compile_reference
        with tempfile.TemporaryDirectory() as t:
            root=Path(t)
            checkout,wrapper,deps,pins=self.fixture(root)
            self.assertEqual(len(pins),13)
            for name in pins:
                path=checkout/name
                original=path.read_bytes()
                for fault in ['changed','missing']:
                    with self.subTest(name=name,fault=fault), patch('qualify_reference.PINS',pins), patch('qualify_reference.run') as compiler:
                        if fault=='changed': path.write_bytes(original+b'changed')
                        else: path.unlink()
                        try:
                            with self.assertRaises(AssertionError):
                                compile_reference(checkout,wrapper,root/'binary',deps,[])
                            compiler.assert_not_called()
                        finally:
                            path.write_bytes(original)

    def test_exact_dependency_closure_is_enforced_after_each_build(self):
        from qualify_reference import compile_reference
        with tempfile.TemporaryDirectory() as t:
            root=Path(t)
            checkout,wrapper,deps,pins=self.fixture(root)
            original=deps.read_text()
            def preprocessor(command):
                if '-M' in command:
                    Path(command[command.index('-MF')+1]).write_text(original)
            with patch('qualify_reference.PINS',pins), patch('qualify_reference.run',side_effect=preprocessor) as compiler:
                _,observed=compile_reference(checkout,wrapper,root/'binary',deps,[])
                self.assertEqual(compiler.call_count,2)
                self.assertIn('-M',compiler.call_args_list[0].args[0])
                self.assertNotIn('-M',compiler.call_args_list[1].args[0])
                self.assertEqual(set(observed),set(pins)|{str(wrapper)})
                extra=checkout/'src/newly_reached.h'
                extra.write_text('not approved')
                for source in [*pins, 'wrapper', 'unexpected']:
                    with self.subTest(source=source):
                        if source=='unexpected':
                            deps.write_text(original.strip()+' '+str(extra)+'\n')
                        else:
                            missing=wrapper if source=='wrapper' else checkout/source
                            deps.write_text(original.replace(str(missing),''))
                        compiler.reset_mock()
                        with self.assertRaises(AssertionError):
                            compile_reference(checkout,wrapper,root/'binary',deps,[])
                        self.assertEqual(compiler.call_count,2, 'post-build guard must stay load-bearing')
                # A fetched source outside the checkout cannot hide as a system
                # dependency. Only the runner's compiler/libc roots are exempt.
                foreign=root/'foreign.h'
                foreign.write_text('foreign non-system header')
                deps.write_text(original.strip()+' '+str(foreign)+'\n')
                with self.assertRaises(AssertionError):
                    compile_reference(checkout,wrapper,root/'binary',deps,[])

    def test_extra_include_is_rejected_before_real_compilation(self):
        from qualify_reference import compile_reference
        with tempfile.TemporaryDirectory() as t:
            root=Path(t)
            checkout,wrapper,deps,pins=self.fixture(root)
            extra=checkout/'src/unpinned.h'
            extra.write_text('synthetic include; never compiled')
            expanded=deps.read_text().strip()+' '+str(extra)+'\n'
            def preprocessor(command):
                if '-M' in command:
                    Path(command[command.index('-MF')+1]).write_text(expanded)
            with patch('qualify_reference.PINS',pins), patch('qualify_reference.run',side_effect=preprocessor) as compiler:
                with self.assertRaises(AssertionError):
                    compile_reference(checkout,wrapper,root/'binary',deps,[])
                compiler.assert_called_once()
                self.assertIn('-M',compiler.call_args.args[0], 'only dependency preprocessing is allowed')
                self.assertFalse((root/'binary').exists())

    def test_missing_preflight_dependency_is_rejected_before_real_compilation(self):
        from qualify_reference import compile_reference
        with tempfile.TemporaryDirectory() as t:
            root=Path(t)
            checkout,wrapper,deps,pins=self.fixture(root)
            complete=deps.read_text()
            deps.unlink()  # no real -MD build has happened
            binary=root/'binary'
            for name in [*pins, 'wrapper']:
                missing=wrapper if name=='wrapper' else checkout/name
                preflight=complete.replace(str(missing),'')
                def compiler_spy(command):
                    if '-M' in command:
                        Path(command[command.index('-MF')+1]).write_text(preflight)
                    else:
                        # If preflight validation is weakened, let the fake
                        # build and its VALID post-build list succeed. Thus a
                        # missing preflight dependency cannot hide behind the
                        # existing post-build guard.
                        deps.write_text(complete)
                        binary.write_bytes(b'synthetic build; never executed')
                with self.subTest(missing=name), patch('qualify_reference.PINS',pins), patch('qualify_reference.run',side_effect=compiler_spy) as compiler:
                    try:
                        with self.assertRaises(AssertionError):
                            compile_reference(checkout,wrapper,binary,deps,[])
                        compiler.assert_called_once()
                        self.assertIn('-M',compiler.call_args.args[0])
                        self.assertFalse(binary.exists())
                        self.assertFalse(deps.exists())
                    finally:
                        binary.unlink(missing_ok=True)
                        deps.unlink(missing_ok=True)

    def test_reference_children_get_only_path_and_c_locale(self):
        from qualify_reference import child_environment
        with patch.dict('os.environ',{'PATH':'/usr/bin:/bin','GITHUB_TOKEN':'synthetic','LD_PRELOAD':'synthetic'},clear=True):
            self.assertEqual(child_environment(),{'PATH':'/usr/bin:/bin','LC_ALL':'C'})


if __name__ == '__main__':
    unittest.main()
