import copy
import json
import tempfile
import unittest
from pathlib import Path
import inventory
from policy import gate, InvalidInstrumentation, PolicyFailure

class Measurement(unittest.TestCase):
    def row(self):
        return dict(family='host', steady=True, outcome='Complete', oracle=True, ledger=True, q22=True, d1=True, allocations=[0,0,0], copies=[0,4,0,0], expected_copies=[0,4,0,0])
    def test_fail_and_report_table(self):
        r = self.row()
        self.assertEqual(gate(r), 'Complete')
        for key in ('oracle','ledger','q22','d1'):
            with self.subTest(key=key), self.assertRaises(PolicyFailure):
                gate(dict(r, **{key:False}))
        for i in range(3):
            a=[0,0,0]; a[i]=1
            with self.assertRaises(PolicyFailure): gate(dict(r, allocations=a))
            self.assertEqual(gate(dict(r, family='flat', allocations=a, d1=False)), 'Complete')
            with self.assertRaises(PolicyFailure): gate(dict(r, family='view', allocations=a))
        self.assertEqual(gate(dict(r, steady=False, allocations=[100,3,2])), 'Complete')
        self.assertEqual(gate(dict(r, family='core', ledger=False, d1=False, allocations=[10,1,2])), 'Complete')
    def test_false_alarms_and_missing_work(self):
        r=self.row()
        # Core transport/header/filler must NOT increase S=4.
        with self.assertRaises(InvalidInstrumentation): gate(dict(r,copies=[0,36,0,0],copy_domain_misattributed=True))
        for key in ('observer_allocation','tracker_growth','production_latency'):
            with self.assertRaises(InvalidInstrumentation): gate(dict(r,**{key:True}))
        for outcome in ('Timeout','Infrastructure','NotRun','ResolutionLimited'):
            self.assertEqual(gate(dict(r,outcome=outcome,oracle=False)), 'Incomplete')
        # Elapsed time never appears in the policy classifier.
        self.assertEqual(gate(dict(r,seconds=99999)), 'Complete')
        self.assertEqual(gate(dict(r,copies=[0,8,0,0],expected_copies=[0,8,0,0])), 'Complete')
        with self.assertRaises(PolicyFailure): gate(dict(r,copies=[0,8,0,0]))
    def test_inventory_current_and_inserted_nonallocating_copy(self):
        inventory.check()
        with tempfile.TemporaryDirectory() as td:
            root=Path(td)
            # Reproduce the exact pinned source closure, not a different parser.
            for p in inventory.files(inventory.ROOT):
                dest=root/p.relative_to(inventory.ROOT); dest.parent.mkdir(parents=True,exist_ok=True); dest.write_bytes(p.read_bytes())
            inventory.check(root)
            p=root/'crates/irig106-tmats/src/document.rs'
            before=p.read_text()
            for mutation in (before+'\nfn unexpected(a: &mut [u8], b: &[u8]) { a.copy_from_slice(b); }\n',before.replace('owned.extend_from_slice(source);','',1),before.replace('owned.extend_from_slice(source);','owned.extend_from_slice(&source[..]);',1)):
                p.write_text(mutation)
                with self.assertRaises(ValueError): inventory.check(root)
            p.write_text(before)
            unknown=root/'scripts/measurement/generated.rs'; unknown.write_text('// unreviewed generated source')
            with self.assertRaises(ValueError): inventory.check(root)
            unknown.unlink()
            p.unlink();p.symlink_to(inventory.ROOT/'crates/irig106-tmats/src/document.rs')
            with self.assertRaises(ValueError):inventory.check(root)
    def test_profile_and_observation_modes_fail_closed(self):
        import run
        run.validate_environment({'CARGO_TERM_COLOR':'always'})
        flags='Running `rustc --crate-name tmats_measure_probe --test -C opt-level=3 -C lto -C codegen-units=1`'
        run.release_flags(flags)
        for bad in (flags.replace('opt-level=3','opt-level=0'),flags.replace('-C lto',''),flags+'\n'+flags):
            with self.assertRaises(ValueError):run.release_flags(bad)
        for key in ('CARGO_PROFILE_RELEASE_OPT_LEVEL','CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS','RUSTFLAGS','RUSTC_WRAPPER','RUSTC_WORKSPACE_WRAPPER'):
            with self.subTest(key=key),self.assertRaises(ValueError):run.validate_environment({key:'override'})
        rows=[['MEASURE','document:admit:4096',str(i)]+['1' if 2<=i<7 else '0']+['0']*12+[str(i==7).lower()] for i in range(8)]
        run.observations(rows,'document:admit:4096',True)
        for mutation in ('missing','paired','identity','scope'):
            bad=copy.deepcopy(rows)
            if mutation=='missing':bad.pop()
            elif mutation=='paired':bad[-1][-1]='false'
            elif mutation=='identity':bad[0][1]='core:single:2'
            else:bad[0][3]='123'
            with self.subTest(mutation=mutation),self.assertRaises(ValueError):run.observations(bad,'document:admit:4096',True)
    def test_matrix_literal_inventory(self):
        import run
        self.assertEqual(len(run.cells()),36)
        self.assertEqual(len(set(run.cells())),36)
        import fixtures
        self.assertEqual(fixtures.manifest(run.cells()),json.loads((inventory.ROOT/'scripts/measurement/matrix.json').read_text()))

if __name__=='__main__': unittest.main()
