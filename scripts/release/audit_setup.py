"""Read-only provider audit. GET only; no auth exchange or settings changes."""
import base64
from datetime import datetime,timezone
import hashlib
import json
from pathlib import Path
import subprocess
import urllib.error
import urllib.request
import engineering as e


def github(path):
    return json.loads(subprocess.check_output(['gh','api','--method','GET',path],text=True))


def registry(name):
    req=urllib.request.Request('https://crates.io/api/v1/crates/'+name,headers={'User-Agent':'TelemetryWorks-irig106-tmats-release-audit (https://github.com/TelemetryWorks/irig106-tmats)'})
    try:
        with urllib.request.urlopen(req,timeout=30) as response:return response.status,json.load(response)
    except urllib.error.HTTPError as error:
        if error.code!=404:raise
        return 404,json.load(error)


def main():
    repo=github('repos/'+e.REPOSITORY)
    main=github('repos/'+e.REPOSITORY+'/commits/main')['sha']
    workflows=github('repos/'+e.REPOSITORY+'/actions/workflows')['workflows']
    env=github('repos/'+e.REPOSITORY+'/environments/crates-io')
    rules=github('repos/'+e.REPOSITORY+'/environments/crates-io/deployment-branch-policies')['branch_policies']
    lib_status,lib=registry('irig106-tmats');cli_status,_=registry('irig106-tmats-cli')
    lib=lib.get('crate',{})
    auth=github('repos/rust-lang/crates-io-auth-action/git/ref/tags/v1.0.6')['object']
    action=base64.b64decode(github('repos/rust-lang/crates-io-auth-action/contents/action.yml?ref='+e.AUTH.split('@')[1])['content']).decode()
    policy_sha=github('repos/TelemetryWorks/.github/commits/main')['sha']
    policy=base64.b64decode(github('repos/TelemetryWorks/.github/contents/docs/TRUSTED-PUBLISHING.md?ref='+policy_sha)['content'])
    reviewers=[r['reviewer']['login'] for p in env['protection_rules'] if p['type']=='required_reviewers' for r in p['reviewers']]
    rows=[]
    def case(name,observed,expected,status='observed'):
        rows.append({'case':name,'observed':observed,'expected':expected,'matches':observed==expected,'meaning':status})
    case('repository',repo['full_name'],e.REPOSITORY)
    case('public repository',repo['private'],False)
    case('default branch',repo['default_branch'],'main')
    case('fresh merged replay base',main,'4bb45d35eac82e1d213e38ce8c51a9e8c7f5f1a3')
    case('no pre-existing publisher workflow',any(w['path']=='.github/workflows/trusted-publishing.yml' for w in workflows),False,'not yet registered as a workflow on main')
    case('intended CI workflow',any(w['path']=='.github/workflows/ci.yml' and w['name']=='CI' for w in workflows),True)
    case('protected environment name',env['name'],'crates-io')
    case('required owner review','joey-huckabee' in reviewers,True)
    case('administrator bypass',env['can_admins_bypass'],False)
    case('custom deployment selection',env['deployment_branch_policy'],{'protected_branches':False,'custom_branch_policies':True})
    case('v* tags eligible',any(r['name']=='v*' and r['type']=='tag' for r in rules),True)
    case('no branch or extra deployment pattern',[(r['name'],r['type']) for r in rules],[('v*','tag')])
    case('library exists',lib_status,200)
    case('library remains placeholder',lib.get('max_version'),'0.0.2','not release readiness')
    case('library TP-only',lib.get('trustpub_only'),True,'does NOT verify publisher repo/workflow/environment binding')
    case('CLI missing',cli_status,404,'owner/coordinator bootstrap remains; never CI or this agent')
    case('auth full-SHA pin',auth,{'sha':e.AUTH.split('@')[1],'type':'commit','url':'https://api.github.com/repos/rust-lang/crates-io-auth-action/git/commits/'+e.AUTH.split('@')[1]})
    case('auth runtime', 'using: "node24"' in action,True)
    case('binary variant source','## Repositories that also ship binaries' in policy.decode(),True)
    case('known-good fixture',e.digest(e.ROOT/'scripts/release/fixtures/irig106-types-0.2.0.crate'),e.KNOWN_GOOD)
    e.known_good();case('served known-good bytes',True,True,'read-only CDN GET compared byte-for-byte to checked-in fixture')
    result={'observed_at':datetime.now(timezone.utc).isoformat(),'scope':'read-only provider analysis; no settings, OIDC, signature, registry upload or release calls',
      'source_base':main,'org_policy_commit':policy_sha,'org_policy_sha256':hashlib.sha256(policy).hexdigest(),
      'publisher_bindings':'NOT VERIFIED: owner must inspect/correct both per-crate bindings; TP-only flag is insufficient',
      'environment_note':'prevent_self_review='+str(next(p for p in env['protection_rules'] if p['type']=='required_reviewers')['prevent_self_review'])+'; recorded only, not changed or required by current org policy',
      'cases':rows}
    out=e.ROOT/'docs/evals/2026-12-09-trusted-publishing-setup.json';out.write_text(json.dumps(result,indent=2)+'\n')
    print(len(rows),'read-only cases;',sum(x['matches'] for x in rows),'match observed engineering assumptions')
    if not all(x['matches'] for x in rows):raise SystemExit('review changed provider facts; do not enable release')

if __name__=='__main__':main()
