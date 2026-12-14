"""Independent fail-closed controls; no auth, publication or settings mutations."""
import copy
import hashlib
import io
import json
from pathlib import Path
import tempfile
import shutil
import unittest
from unittest.mock import patch
import engineering as e


class EngineeringPolicy(unittest.TestCase):
    def setUp(self):
        self.configs={x:e.load_workflow(e.ROOT/'.github/workflows'/x) for x in e.WORKFLOWS}
        e.check_policy(self.configs)  # Non-vacuous positive before EVERY fault.

    def test_real_workflow_policy_and_blocked_routes(self):
        self.assertEqual(len(self.configs),3)
        self.assertEqual(self.configs[e.WORKFLOWS[0]]['on'],{'workflow_dispatch':{}})

    def test_each_capability_or_authority_regression_is_rejected(self):
        top,build,core=e.WORKFLOWS
        faults=[
            ('PR trigger',lambda c:c[top]['on'].update({'pull_request':{}})),
            ('tag trigger',lambda c:c[top]['on'].update({'push':{'tags':['v*']}})),
            ('release trigger',lambda c:c[top]['on'].update({'release':{'types':['published']}})),
            ('manual arming',lambda c:c[top]['on']['workflow_dispatch'].update({'inputs':{'publish':{'type':'boolean'}}})),
            ('top privilege',lambda c:c[top]['permissions'].update({'contents':'write'})),
            ('OIDC privilege',lambda c:c[top]['jobs']['publish']['permissions'].update({'id-token':'write'})),
            ('release privilege',lambda c:c[top]['jobs']['github-release']['permissions'].update({'contents':'write'})),
            ('publish unlocked',lambda c:c[top]['jobs']['publish'].update({'if':"${{ needs.gate.outputs.publish == 'true' }}"})),
            ('GitHub release unlocked',lambda c:c[top]['jobs']['github-release'].update({'if':'${{ true }}'})),
            ('verify unlocked',lambda c:c[top]['jobs']['verify'].update({'if':'${{ true }}'})),
            ('first stop removed',lambda c:c[top]['jobs']['publish']['steps'].pop(0)),
            ('first stop neutralised',lambda c:c[top]['jobs']['publish']['steps'][0].update({'run':'true'})),
            ('floating auth',lambda c:c[top]['jobs']['publish']['steps'][1].update({'uses':'rust-lang/crates-io-auth-action@v1'})),
            ('wrong environment',lambda c:c[top]['jobs']['publish'].update({'environment':'production'})),
            ('secret token',lambda c:c[top]['jobs']['publish']['steps'][1].update({'env':{'CARGO_REGISTRY_TOKEN':'${{ secrets.TOKEN }}'}})),
            ('wrong auth registry',lambda c:c[top]['jobs']['publish']['steps'][1].update({'with':{'url':'https://example.com'}})),
            ('pinned impostor',lambda c:c[top]['jobs']['gate']['steps'][0].update({'uses':'attacker/checkout@'+'a'*40})),
            ('branch checkout',lambda c:c[top]['jobs']['gate']['steps'][0]['with'].update({'ref':'main'})),
            ('persistent checkout credentials',lambda c:c[top]['jobs']['gate']['steps'][0]['with'].update({'persist-credentials':True})),
            ('inherited secrets',lambda c:c[top]['jobs']['build'].update({'secrets':'inherit'})),
            ('wrong dependency',lambda c:c[top]['jobs']['publish'].update({'needs':['gate']})),
            ('extra top-level signing job',lambda c:c[top]['jobs'].update({'attest':{}})),
            ('signing artifacts input',lambda c:c[build]['on']['workflow_call']['inputs'].update({'artifact':{'type':'string'}})),
            ('signing lock removed',lambda c:c[build]['jobs']['attest'].update({'if':'${{ inputs.publish }}'})),
            ('signing capability',lambda c:c[build]['jobs']['attest']['permissions'].update({'attestations':'write'})),
            ('signing step',lambda c:c[build]['jobs']['attest']['steps'].append({'uses':'actions/attest-build-provenance@'+'a'*40})),
            ('arbitrary runner',lambda c:c[core]['jobs']['native'].update({'if':'${{ true }}'})),
            ('mutated builder',lambda c:c[top]['jobs']['build'].update({'uses':'./.github/workflows/not-this-builder.yml'})),
        ]
        for label,fault in faults:
            with self.subTest(label=label):
                c=copy.deepcopy(self.configs);fault(c)
                with self.assertRaises(ValueError):e.check_policy(c)

    def test_secrets_are_rejected_at_every_workflow_scope(self):
        for workflow in e.WORKFLOWS:
            job=next(iter(self.configs[workflow]['jobs']))
            for scope in ['workflow','job','step']:
                for expression in ['${{ secrets.CRATES_TOKEN }}', "${{ SECRETS ['CRATES_TOKEN'] }}", "${{ secrets\n['CRATES_TOKEN'] }}"]:
                    with self.subTest(workflow=workflow,scope=scope,expression=expression):
                        c=copy.deepcopy(self.configs)
                        target=c[workflow] if scope=='workflow' else c[workflow]['jobs'][job]
                        if scope=='step':
                            target=target['steps'][0]
                        target['env']={'T':expression}
                        with self.assertRaises(ValueError):e.check_policy(c)

    def test_unapproved_commands_are_rejected_in_existing_and_new_jobs(self):
        commands=[
            'cargo publish --workspace',
            'cargo publish --workspace --dry-run; cargo publish --workspace',
            'python3 scripts/release/engineering.py policy; cargo publish --workspace',
            'python3 scripts/release/engineering.py policy\ncargo publish --workspace',
            'gh release create v0.1.0',
            'cargo owner --add attacker',
            'cargo yank --version 0.1.0 irig106-tmats',
            'curl -X PUT https://crates.io/api/v1/crates/new',
        ]
        for workflow in e.WORKFLOWS:
            job=next(iter(self.configs[workflow]['jobs']))
            for scope in ['existing job','new job']:
                for command in commands:
                    with self.subTest(workflow=workflow,scope=scope,command=command):
                        c=copy.deepcopy(self.configs)
                        if scope=='new job':
                            c[workflow]['jobs']['extra']={'runs-on':'ubuntu-24.04','permissions':{'contents':'read'},'steps':[{'run':command}]}
                        else:
                            c[workflow]['jobs'][job]['steps'].append({'run':command})
                        with self.assertRaises(ValueError):e.check_policy(c)
        # Pin the reviewer's packages-step example independently of new jobs.
        c=copy.deepcopy(self.configs)
        c[e.WORKFLOWS[1]]['jobs']['packages']['steps'].append({'run':'cargo publish --workspace'})
        with self.assertRaises(ValueError):e.check_policy(c)

    def test_alternate_registry_token_name_is_rejected_without_secret_expression(self):
        for workflow in e.WORKFLOWS:
            for key in ['CARGO_REGISTRY_TOKEN','CARGO_REGISTRIES_CRATES_IO_TOKEN']:
                with self.subTest(workflow=workflow,key=key):
                    c=copy.deepcopy(self.configs);c[workflow]['env']={key:'placeholder'}
                    with self.assertRaises(ValueError):e.check_policy(c)

    def test_execution_context_cannot_override_an_approved_command(self):
        for workflow in e.WORKFLOWS:
            for scope,key,value in [
                ('step','shell','bash scripts/release/evil.sh {0}'),
                ('step','shell','python3 scripts/evil.py {0}'),
                ('step','working-directory','scripts/evil'),
                ('step','continue-on-error',True),
                ('job','defaults',{'run':{'shell':'python3 scripts/evil.py {0}'}}),
                ('workflow','defaults',{'run':{'shell':'bash scripts/release/evil.sh {0}'}}),
                ('job','container',{'image':'unreviewed:latest'}),
                ('job','services',{'hook':{'image':'unreviewed:latest'}}),
                ('job','runs-on','self-hosted'),
                ('job','runs-on','${{ inputs.unchecked }}'),
            ]:
                with self.subTest(workflow=workflow,scope=scope,key=key,value=value):
                    c=copy.deepcopy(self.configs);job=next(iter(c[workflow]['jobs'].values()))
                    target=c[workflow] if scope=='workflow' else job if scope=='job' else job['steps'][0]
                    target[key]=value
                    with self.assertRaises(ValueError):e.check_policy(c)
            for scope in ['workflow','job','step']:
                for key,value in [('BASH_ENV','scripts/release/hook.sh'),('PYTHONPATH','scripts/evil'),('CARGO_ALIAS_CYCLONEDX','publish'),('UNREVIEWED','value')]:
                    with self.subTest(workflow=workflow,scope=scope,env=key):
                        c=copy.deepcopy(self.configs);job=next(iter(c[workflow]['jobs'].values()))
                        target=c[workflow] if scope=='workflow' else job if scope=='job' else job['steps'][0]
                        target['env']={key:value}
                        with self.assertRaises(ValueError):e.check_policy(c)
        # Existing core defaults are allowed ONLY at their reviewed value.
        c=copy.deepcopy(self.configs)
        c[e.WORKFLOWS[2]]['jobs']['native']['defaults']['run']['shell']='python3 scripts/evil.py {0}'
        with self.assertRaises(ValueError):e.check_policy(c)
        c=copy.deepcopy(self.configs)
        c[e.WORKFLOWS[2]]['jobs']['native']['defaults']['run']['working-directory']='scripts/evil'
        with self.assertRaises(ValueError):e.check_policy(c)

    def test_secret_context_is_rejected_even_in_allowed_name_keys(self):
        # Environment-key restrictions must not hide removal of the global scan.
        for workflow in e.WORKFLOWS:
            for scope in ['workflow','job','step']:
                for expression in ['${{ secrets.CRATES_TOKEN }}', "${{ SECRETS ['CRATES_TOKEN'] }}", "${{ secrets\n['CRATES_TOKEN'] }}"]:
                    with self.subTest(workflow=workflow,scope=scope,expression=expression):
                        c=copy.deepcopy(self.configs);job=next(iter(c[workflow]['jobs'].values()))
                        target=c[workflow] if scope=='workflow' else job if scope=='job' else job['steps'][0]
                        target['name']=expression
                        with self.assertRaises(ValueError):e.check_policy(c)

    def test_repository_variables_are_rejected_even_in_allowed_name_keys(self):
        for workflow in e.WORKFLOWS:
            for scope in ['workflow','job','step']:
                for expression in ['${{ vars.CRATES_TOKEN }}', "${{ VARS ['CRATES_TOKEN'] }}", "${{ vars\n['CRATES_TOKEN'] }}"]:
                    with self.subTest(workflow=workflow,scope=scope,expression=expression):
                        c=copy.deepcopy(self.configs);job=next(iter(c[workflow]['jobs'].values()))
                        target=c[workflow] if scope=='workflow' else job if scope=='job' else job['steps'][0]
                        target['name']=expression
                        with self.assertRaises(ValueError):e.check_policy(c)
        c=copy.deepcopy(self.configs)
        c[e.WORKFLOWS[1]]['jobs']['packages']['env']={'T':'${{ vars.CRATES_TOKEN }}'}
        with self.assertRaises(ValueError):e.check_policy(c)

    def test_reusable_calls_cannot_escape_the_reviewed_workflows(self):
        for reference in ['attacker/release/.github/workflows/publish.yml@'+'a'*40,'./.github/workflows/unchecked.yml']:
            with self.subTest(reference=reference):
                c=copy.deepcopy(self.configs)
                c[e.WORKFLOWS[1]]['jobs']['native']['uses']=reference
                with self.assertRaises(ValueError):e.check_policy(c)
        c=copy.deepcopy(self.configs)
        c[e.WORKFLOWS[1]]['jobs']['native']['with']['os']='self-hosted'
        with self.assertRaises(ValueError):e.check_policy(c)

    def test_reviewed_workflow_inventory_is_closed_and_regular(self):
        expected={'build-binaries-core.yml','build-binaries.yml','ci.yml','on-demand.yml','scorecard.yml','trusted-publishing.yml','zizmor.yml'}
        self.assertEqual(e.REVIEWED_WORKFLOW_FILES,expected)
        e.check_workflow_inventory(e.ROOT/'.github/workflows')
        faults=[('extra',name) for name in ['extra.yml','extra.yaml','README.md']]
        faults += [('missing',name) for name in sorted(expected)]
        faults += [('directory','ci.yml'),('symlink','ci.yml')]
        for fault,name in faults:
            with self.subTest(fault=fault,name=name),tempfile.TemporaryDirectory() as d:
                root=Path(d);directory=root/'workflows';directory.mkdir()
                for filename in expected:(directory/filename).write_text('{}')
                e.check_workflow_inventory(directory)  # Positive before each fault.
                path=directory/name
                if fault=='extra':path.write_text('{}')
                else:
                    path.unlink()
                    if fault=='directory':path.mkdir()
                    elif fault=='symlink':
                        target=root/'outside.yml';target.write_text('{}')
                        path.symlink_to(target)
                with self.assertRaises(ValueError):e.check_workflow_inventory(directory)

    def test_policy_cli_checks_inventory_before_loading_workflows(self):
        with patch('sys.argv',['engineering.py','policy']):e.main()
        with patch('sys.argv',['engineering.py','policy']),patch.object(e,'check_workflow_inventory',side_effect=ValueError('inventory')) as inventory,patch.object(e,'load_workflow') as loader:
            with self.assertRaisesRegex(ValueError,'inventory'):e.main()
            inventory.assert_called_once_with(e.ROOT/'.github/workflows')
            loader.assert_not_called()

    def test_event_matrix_cannot_arm_a_manual_plan(self):
        sha='a'*40
        # Context shapes include PRs, forks, push/tag, release, call, schedule
        # and manual runs from branch/tag, plus attempted environment arming.
        for event in ['pull_request','pull_request_target','push','release','workflow_call','workflow_run','schedule','workflow_dispatch']:
            for ref in ['refs/heads/main','refs/heads/topic','refs/tags/v0.1.0']:
                with self.subTest(event=event,ref=ref),patch.dict('os.environ',{'GITHUB_REF':ref,'PUBLISH':'true','RELEASE_AUTHORIZED':'true'}):
                    if event=='workflow_dispatch':self.assertEqual(e.plan(event,e.REPOSITORY,sha)['publish'],'false')
                    else:
                        with self.assertRaises(ValueError):e.plan(event,e.REPOSITORY,sha)
        for repository in ['attacker/irig106-tmats','TelemetryWorks/not-tmats','']:
            with self.assertRaises(ValueError):e.plan('workflow_dispatch',repository,sha)
        for sha in ['main','a'*39,'A'*40,'a'*40+'\n']:
            with self.assertRaises(ValueError):e.plan('workflow_dispatch',e.REPOSITORY,sha)

    def test_real_upload_is_rejected_before_subprocess(self):
        for args in [['cargo','publish'],['cargo','publish','--workspace','--no-verify']]:
            with self.subTest(args=args),patch('subprocess.run') as child:
                with self.assertRaises(ValueError):e.run(args)
                child.assert_not_called()
        with patch('subprocess.run') as child:
            child.return_value.stdout='dry-run'
            self.assertEqual(e.run(['cargo','publish','--dry-run']),'dry-run')
            child.assert_called_once()

    def test_duplicate_workflow_key_is_not_silently_overridden(self):
        with tempfile.TemporaryDirectory() as d:
            p=Path(d)/'x.yml';p.write_text('{"on":{},"on":{"push":{}}}')
            with self.assertRaises(ValueError):e.load_workflow(p)

    def test_known_good_fixture_is_independent_of_fresh_downloads(self):
        fixture=e.ROOT/'scripts/release/fixtures/irig106-types-0.2.0.crate'
        self.assertEqual(hashlib.sha256(fixture.read_bytes()).hexdigest(),e.KNOWN_GOOD)
        lock=(e.ROOT/'Cargo.lock').read_text()
        self.assertIn('checksum = "'+e.KNOWN_GOOD+'"',lock)

    def test_corrupt_fixture_refuses_before_any_network_call(self):
        with tempfile.TemporaryDirectory() as d,patch.object(e,'ROOT',Path(d)),patch('urllib.request.urlopen') as remote:
            fixture=Path(d)/'scripts/release/fixtures/irig106-types-0.2.0.crate';fixture.parent.mkdir(parents=True);fixture.write_bytes(b'not trusted')
            with self.assertRaises(ValueError):e.known_good()
            remote.assert_not_called()

    def test_one_registry_download_is_compared_to_pinned_fixture_not_another_download(self):
        fixture=(e.ROOT/'scripts/release/fixtures/irig106-types-0.2.0.crate').read_bytes()
        for bytes_,url,ok in [(fixture,'https://static.crates.io/example',True),(b'wrong','https://static.crates.io/example',False),(fixture+b'extra','https://static.crates.io/example',False),(fixture,'https://wrong.example/',False)]:
            with self.subTest(url=url,length=len(bytes_)):
                response=io.BytesIO(bytes_);response.url=url
                with patch('urllib.request.urlopen',return_value=response) as remote:
                    if ok:e.known_good()
                    else:
                        with self.assertRaises(ValueError):e.known_good()
                    remote.assert_called_once()



class CandidateIntegrity(unittest.TestCase):
    def setUp(self):
        self.temp=tempfile.TemporaryDirectory();self.root=Path(self.temp.name)
        self.inputs=self.root/'inputs';self.inputs.mkdir();self.bundle=self.root/'bundle'
        self.sha='a'*40;self.version='0.1.0'
        for n in e.PACKAGES:(self.inputs/f'{n}-{self.version}.crate').write_bytes((n+' literal archive').encode())
        for t in ['x86_64-unknown-linux-gnu','x86_64-pc-windows-msvc','aarch64-apple-darwin']:
            stem=f'tmats-{self.version}-{t}'
            (self.inputs/f'{stem}.tar.gz').write_bytes(b'literal archive bytes')
            (self.inputs/f'{stem}.cdx.json').write_text(json.dumps({'bomFormat':'CycloneDX','specVersion':'1.5','metadata':{'component':{'type':'application','name':'tmats','version':self.version},'properties':[{'name':'cdx:rustc:sbom:target:triple','value':t}]}}))
            (self.inputs/f'{stem}.build.json').write_text(json.dumps({'target':t,'version':self.version,'source-sha':self.sha,'rust-version':e.RUST_VERSION}))
        self.ids=[patch.object(e,'version',return_value=self.version),patch.object(e,'identity',return_value=self.sha)]
        for p in self.ids:p.start()

    def tearDown(self):
        for p in self.ids:p.stop()
        self.temp.cleanup()

    def freeze(self):e.freeze(self.inputs,self.bundle);return e.verify_bundle(self.bundle)

    def test_positive_inventory_is_unsigned(self):
        meta=self.freeze();self.assertEqual(len(meta['files']),11)
        self.assertIs(meta['publish'],False);self.assertIs(meta['signed'],False)

    def test_corrupt_missing_extra_duplicate_and_traversal_are_refused(self):
        self.freeze()
        original={p.name:p.read_bytes() for p in self.bundle.iterdir()}
        cases=['corrupt','missing','extra','duplicate','traversal','self-checksum','swapped metadata','self-consistent missing native files','wrong SBOM target']
        for case in cases:
            with self.subTest(case=case):
                for p in self.bundle.iterdir():p.unlink()
                for n,b in original.items():(self.bundle/n).write_bytes(b)
                crate=self.bundle/'irig106-tmats-0.1.0.crate';sums=self.bundle/'SHA256SUMS'
                if case=='corrupt':crate.write_bytes(b'wrong')
                elif case=='missing':crate.unlink()
                elif case=='extra':(self.bundle/'extra').write_bytes(b'wrong')
                elif case=='duplicate':sums.write_text(sums.read_text()+sums.read_text().splitlines()[0]+'\n')
                elif case=='traversal':sums.write_text(e.KNOWN_GOOD+'  ../outside\n')
                elif case=='self-checksum':sums.write_text(e.KNOWN_GOOD+'  SHA256SUMS\n')
                elif case=='self-consistent missing native files':
                    m=json.loads((self.bundle/'engineering.json').read_text());omitted=next(x for x in m['files'] if x.endswith('.tar.gz'));m['files'].remove(omitted);(self.bundle/omitted).unlink();(self.bundle/'engineering.json').write_text(json.dumps(m))
                    sums.write_text(''.join(f'{e.digest(p)}  {p.name}\n' for p in sorted(self.bundle.iterdir()) if p.name!='SHA256SUMS'))
                elif case=='wrong SBOM target':
                    bom=next(self.bundle.glob('*.cdx.json'));m=json.loads(bom.read_text());m['metadata']['properties'][0]['value']='wrong';bom.write_text(json.dumps(m))
                    sums.write_text(''.join(f'{e.digest(p)}  {p.name}\n' for p in sorted(self.bundle.iterdir()) if p.name!='SHA256SUMS'))
                else:
                    m=json.loads((self.bundle/'engineering.json').read_text());m['signed']=True
                    (self.bundle/'engineering.json').write_text(json.dumps(m))
                    sums.write_text(''.join(f'{e.digest(p)}  {p.name}\n' for p in sorted(self.bundle.iterdir()) if p.name!='SHA256SUMS'))
                with self.assertRaises(ValueError):e.verify_bundle(self.bundle)

    def test_source_toolchain_target_and_inventory_mismatches_fail(self):
        record=next(self.inputs.glob('*.build.json'));original=record.read_text()
        for key,value in [('source-sha','b'*40),('rust-version','1.85.0'),('version','9.9.9')]:
            with self.subTest(key=key):
                m=json.loads(original);m[key]=value;record.write_text(json.dumps(m))
                with self.assertRaises(ValueError):e.freeze(self.inputs,self.bundle)
                shutil.rmtree(self.bundle)
        record.write_text(original)
        (self.inputs/'unknown.crate').write_bytes(b'extra')
        with self.assertRaises(ValueError):e.freeze(self.inputs,self.bundle)

    def test_symlink_input_fails_before_any_freeze(self):
        try:(self.inputs/'bad').symlink_to(next(self.inputs.glob('*.crate')))
        except OSError:self.skipTest('host cannot create symlink')
        with self.assertRaises(ValueError):e.freeze(self.inputs,self.bundle)

if __name__=='__main__':unittest.main()
