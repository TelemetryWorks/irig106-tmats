# Trusted-publishing engineering, with publication disabled

Coordinator assignment, 2026-12-09, on main `4bb45d35` (#291 merge).
**This is not release authorization or completed family-12 adoption.** No crate,
GitHub release, signature or attestation is created. The independent WRT-007/008
retry-policy owner question remains pending; no writer Rust or requirement is
changed here.

Authority is [RELEASING](../RELEASING.md), L3-REL-014/016 and the organization
[binary variant at `8307e2a`](https://github.com/TelemetryWorks/.github/blob/8307e2a497c2e31d7f924812fbb681f897637d55/docs/TRUSTED-PUBLISHING.md#repositories-that-also-ship-binaries).
The organization source SHA-256 is
`7906f99772c7c0847ec04e0c34d0090ac86c2b65ca555973a7b4cb81e0ed5700`.
Its dated layout/rollout observations are historical; this repository already
uses `crates/` and `apps/`. Protocol requirements remain authoritative.

## Executable engineering boundary

`trusted-publishing.yml` is named **Trusted publishing**, with the required
`gate`, `build`, `publish`, `github-release`, `verify` and
`publish-path-check` job IDs. There is no top-level attestation job.

- The only entry is **workflow_dispatch**, with no inputs. There are NO PR,
  tag-push, release or workflow-run triggers. This is the coordinator's explicit
  engineering restriction; the org's usual PR dry-run entry is not enabled.
  Ordinary CI validates files/tests without invoking this workflow.
- Gate output is literally `publish=false` on every accepted manual context,
  including a dispatch from a tag. Non-manual events and foreign repositories
  refuse. Source checkout is always `github.sha`, never a gate-provided ref.
- All top-level and job permissions are **contents: read only**. There is no
  `id-token`, attestation or release write permission anywhere in the call chain.
  No job inherits secrets; checkout credentials are never persisted.
- `publish`, `github-release`, `verify` and the builder's nested signing slot
  each have a literal-false prefix AND their independent event/tag guard.
  Each begins with an unconditional failing **Engineering lock** step. The
  publish slot names protected `crates-io`, but never reaches an approval request.
- The auth action is reserved at full official v1.0.6 SHA
  `3268eb413133e2960fa4ae0e963ca76380c54cd9`, once per future library/CLI wave,
  behind those stops. It cannot execute or obtain a token. No token output is
  consumed, no stored token is read, and **there is no real upload command**.
  The helper itself rejects `cargo publish` unless `--dry-run` is present.

Changing registrations, environments, repository variables, a dispatch payload
or a gate output cannot arm this source. A future reviewed activation commit,
after separate owner authorization, must implement the outstanding release
protocol and change the locks/permissions/triggers. **Do not merely flip false.**
An actor who can rewrite workflows can rewrite controls; required code review
and the independently enforced environment remain necessary external boundaries.
This PR changes none of those settings.

## Unsigned candidate path

The caller invokes `build-binaries.yml`; it rejects a requested publishing
mode and delegates its fixed hosted-OS matrix to read-only
`build-binaries-core.yml`. Arbitrary/self-hosted runner inputs are refused
before scheduling. The same-repository calls use GitHub.com's modern
[`$/` syntax](https://docs.github.com/en/actions/how-tos/reuse-automations/reuse-workflows#calling-a-reusable-workflow),
the same-commit equivalent of the org document's `./` spelling. There are no
caller-selected signing artifacts. The nested **Checksums and attestations**
slot is explicitly unavailable, not a successful signing check.

After merge, a coordinator may run this **unsigned engineering preview**:

1. Package/verify both current workspace crates in dependency order with
   `cargo publish --workspace --locked --dry-run`, then create the `.crate`
   files with `cargo package --workspace --locked --no-verify`. Never upload.
2. Build the current CLI on Ubuntu, Windows and macOS hosted runners, using
   exact Rust **1.100.1**. Record the actual native target and full `rustc -vV`.
   Smoke-test the existing help/version interface, including both lockstep
   versions. This is the current scaffold, NOT completed CLI or platform acceptance.
3. Generate a per-binary CycloneDX 1.5 SBOM from the same target/all-features
   context using the org/core tool pin **cargo-cyclonedx 0.5.9 --locked**.
   Record source, target, features and exact toolchain alongside each archive.
   This adds no project dependency. It does not certify full system-library
   inventory or confer a SLSA level.
4. Collect exactly two crates plus three native archive/SBOM/build-record triples.
   Reject colliding names, symlinks, missing/extra files, wrong source/version/
   toolchain/targets and wrong binary SBOM identities. Freeze `engineering.json`
   with `publish=false`, `signed=false`, and one strict `SHA256SUMS`.
5. Download this run/attempt's immutable unsigned bundle. Revalidate its exact
   inventory and bytes; independently repackage without compiling and compare
   both `.crate` files byte for byte. No environment or auth action is entered.
6. Exercise the public registry download path with the checked-in
   `irig106-types 0.2.0` fixture, whose trusted hash is already in main's
   Cargo.lock: `61da023e3fbd8212095e55be1fbff57ee52432870202fdc9a29c42f1c2cf5789`.
   Compare ONE served archive to that existing file, not two fresh downloads.

GitHub Actions CI artifacts are the only uploads; these are unsigned engineering
outputs with seven-day retention, not GitHub release assets or registry uploads.
Rerun the complete preview/new run; attempt-qualified artifacts deliberately
refuse mixing outputs from partial reruns. No old artifact is overwritten.
The three new workflow files use JSON syntax (valid YAML) with version comments,
so their complete structure is inspectable using Python's standard library,
without a new YAML parser dependency or a hand-written YAML parser.

## Provider measurements and qualification

The [read-only audit](../evals/2026-12-09-trusted-publishing-setup.json) records
**21 actual provider observations** and their retrieval time. All matched the
engineering assumptions, not release readiness. It used GET requests only:
no settings writes, workflow dispatch, authentication exchange or publication.

Observed: library `0.0.2` exists and is TP-only; the CLI API returns 404. The
existing `crates-io` environment requires `joey-huckabee`, disables admin bypass
and permits only `v*` tags. Its self-review flag is recorded without changing
policy. **The per-crate publisher bindings were not verified**: a public TP-only
flag does not prove repository/workflow/environment registration.
The audit is a dated pre-adoption snapshot, not a future activation approver.

The standard-library [test suite](../../scripts/release/test_engineering.py)
contains positive controls before 28 capability/configuration faults, a
24-context event/ref matrix, strict candidate-integrity faults and a known-good
registry oracle. It checks original versus rehashed inventory omissions,
wrong SBOM targets, source/toolchain drift, duplicate keys, symlinks, path
traversal and missing/extra files. Local real checks exercised package/dry-run
and exact repackage bytes, native Linux binary/SBOM creation, and the live
known-good download. Windows/macOS candidate execution awaits the post-merge
manual preview; declaration of a matrix is not execution evidence.

Zizmor 1.33.1's regular audit accepts the actual workflows without findings.
Actionlint 1.7.12 predates `$/` support and reports only its two syntax false
positives; a temporary syntax-only `$/` → `./` adapter passes schema/expression
checks without altering the real files. GitHub documents both as same-commit
references. No security audit is disabled or globally suppressed.

## Exact remaining owner/coordinator steps

1. **Owner, now and independently of this PR:** inspect/correct the existing
   library Trusted Publisher binding. It must require `TelemetryWorks/irig106-tmats`,
   filename `trusted-publishing.yml`, environment `crates-io`. Do not wait for
   CLI bootstrap or activation. The observed TP-only flag does NOT prove that
   environment binding: without it, a writer could push another workflow with
   the same filename and OIDC permission on a branch and request a library
   token. This possible exposure predates this PR; no binding is claimed verified.
2. **Owner/coordinator only:** if the CLI is still absent, separately authorize
   and perform the existing one-time name bootstrap under RELEASING's
   2026-11-15 exception. This task does NOT authorize it; CI and this agent
   never create, request, store or handle its token. Revoke the one-day
   bootstrap token immediately.
3. **Owner:** register the CLI publisher after bootstrap with the same repository,
   workflow filename and protected environment as item 1. Enable CLI TP-only
   before a later upload and reconfirm the library's TP-only setting and binding.
   No token fallback.
4. **Owner:** reconfirm required owner approval, disabled administrator bypass,
   and **tag-only `v*`** deployment eligibility on `crates-io`, and require
   review of workflow changes. Also restrict **creation** of `v*` tags to the
   authorized release actor, reviewing ruleset bypasses. A read-only GET of
   ruleset `28340622` on 2026-12-09 confirmed deletion/non-fast-forward/update
   rules but NO creation rule, with a RepositoryRole bypass. Tag-only eligibility
   therefore does not currently restrict which writer can initiate a deployment;
   the required environment reviewer is the sole approval gate. Record that
   limitation until the owner changes or explicitly accepts it. This task
   changes no environment, tag rule or registration.
5. **Coordinator:** after merge, run/review the unsigned manual preview at an
   immutable reviewed head. All three OS candidates, SBOM/source/toolchain
   identities, package byte comparisons and the known-good oracle must pass.
   Finish the independent RELEASE-0.1 gates, including the pending WRT policy.
6. **Owner:** separately authorize real release activation and the exact release
   set/version. No approval of this engineering PR is inferred to do that.
7. **Coordinator, in a new reviewed activation PR:** complete the remote annotated
   tag/main/exact-CI gate and dated changelog/notes checks; self-attestation of
   the builder's own bundle; non-compiling per-wave OIDC publication and all
   served-crate comparisons (already-published versions included); verified
   draft/resume/no-replacement GitHub release; provenance, bounded docs.rs and
   clean exact-version install verification. Only then grant the narrowly scoped
   write permissions, replace unconditional stops and add approved tag triggers.
   Preserve the no-PR publishing boundary and never add a stored-token route.
8. **Owner/coordinator:** review the actual qualified release evidence, then
   authorize/push the annotated release tag. No tag is created here.

Those final release jobs are intentionally unimplemented hard stops, not
pretend successes. Family 12 and release execution stay OPEN. This engineering
boundary provides a useful, tested no-authority candidate path while settings,
owner authorization and the remaining activation work are outstanding.

## #292 R1: workflow-wide capability regression controls

The review at `51ea124d` found that the policy checker inspected secret
expressions only inside steps and did not constrain workflow shell programs.
The existing workflows were inert, but job/workflow `env` and new build steps
could bypass the intended regression checks. New tests reproduced 49 failures
before the fix (before adding the two compound-command probes).

The checker now inspects each entire serialized workflow for secret expressions
(the reserved context name, case-insensitive, including multiline access) and both default/named-registry token
variable forms. Every `run:` in every job, including a newly added job, must
exactly match a reviewed engineering command. This rejects command chaining,
newlines and direct publishing/release/owner/yank/API-write commands; it does
not try to parse shell or accept an upload because another command says
`--dry-run`. The workflows themselves are byte-identical to the reviewed head.
The existing 28 faults now have 82 additional scope/command/token fault cases
across three new tests, giving 15 test methods in total.

These controls are regression tests, not a sandbox for arbitrary source changes.
Workflow/script changes still require review. The setup list now prioritizes the
unverified library environment binding and records the missing tag-creation
restriction. No setting or registration was changed. RELEASING retains its
original **draft for review** status; this engineering PR does not promote it.

Four checker mutants ran separately through all 15 Python tests, with a
30-second timeout per run and no working-tree source mutation:

| Checker mutant | Result | Failing subtests |
| --- | --- | ---: |
| Remove workflow-wide secret check | KILLED | 27 |
| Remove exact command allowlist | KILLED | 41 |
| Replace exact command equality with substring matching | KILLED | 10 |
| Remove registry-variable check | KILLED | 3 |

The unmodified suite passes 15/15. These are script-level tests, not Rust lib,
integration or doctest runs; workflows and Rust source have not changed in
this revision. Normal PR CI retains the full workspace checks.

## #292 R2: pin the execution context and workflow inventory

The review at `0151cc6d` found that approved `run:` text could execute through
an unapproved adjacent shell/default or environment hook. Repository variables
and job containers/services also escaped the previous checker. Two new tests
reproduced 86 accepted faults before this fix. The three release workflow files themselves
remain unchanged and inert.

Workflow, job and step keys are now closed allowlists. There is no workflow
environment or default; no custom step shell, working directory or ignored
failure; and no job container/service. The only job defaults/environment are
the native core's exact bash shell and `CARGO_BUILD_JOBS=2`. Runner selection
is pinned to the existing Ubuntu label or the core's guarded `inputs.os`; no
self-hosted override is accepted. The only step
environment is the preflight's exact `REQUESTED_PUBLISH` binding. Hook and alias
variables therefore cannot alter an approved command. `vars` is rejected
workflow-wide, including bracket, case-varied and multiline access, just like
`secrets`. Two same-commit reusable calls and their inputs are pinned so a
changed call cannot escape to an unchecked workflow.

The policy CLI checks the directory inventory BEFORE loading any workflow:
exactly `build-binaries-core.yml`, `build-binaries.yml`, `ci.yml`, `scorecard.yml`,
`trusted-publishing.yml` and `zizmor.yml`, each a regular file, never a symlink.
The release execution allowlists inspect only the three release file bodies;
the other three retain their own reviews/audits. Adding a workflow forces a
reviewed inventory/scope decision rather than silently escaping inspection.
Tests cover extra `.yml`/`.yaml` files, missing entries, directories, symlinks,
and CLI wiring. Positive controls accept the real configuration before faults.
Secret references in permitted scalar fields pin the global scan independently
of the stricter environment checks. The isolated Python baseline passes 21/21.

No release workflow, Rust source, Cargo manifest, lockfile, provider setting
or publisher registration changed. The
WRT-007/008 owner decision is recorded separately on a local branch from main;
its implementation remains gated on #292 merging, not stacked on this PR.

Thirteen checker mutants each ran separately through all 21 isolated Python
tests, with a 30-second timeout per run and no working-tree source mutation:

| Removed check | Result | Failing subtests |
| --- | --- | ---: |
| step-keys | KILLED | 12 |
| workflow-keys | KILLED | 15 |
| job-keys | KILLED | 6 |
| runner-selection | KILLED | 6 |
| job-defaults | KILLED | 4 |
| job-environment | KILLED | 12 |
| step-environment | KILLED | 12 |
| repository-variables | KILLED | 24 |
| reusable-calls | KILLED | 3 |
| inventory-set | KILLED | 9 |
| inventory-file-types | KILLED | 2 |
| inventory-cli-wiring | KILLED | 1 |
| global-secret-scan | KILLED | 24 |

These are full script-suite runs, not Rust lib/integration/doctest mutants.
The original R1 table above records the earlier 15-test suite at its own head.

### CI pin-comment maintenance

At `41882941`, the online workflow audit found seven stale `# v1` comments in
`ci.yml`: the upstream moving tag now points to
`d915a31d3cb64096b97269d1c7dd6373c82e7d31`, verified by a GitHub GET on
2026-12-10. The existing immutable pin remains
`683b588c487a69d01f6c6ddf40f036ff682cc2c8`; only the comments now identify it
as a pinned commit with the toolchain selected below. No action version,
permission, trigger, command or executable workflow instruction changes.
Zizmor's regular online audit passes with no ignores or audit suppression.
The three release workflow files remain byte-identical to `0151cc6d`.
