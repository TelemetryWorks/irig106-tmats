# Inert trusted-publishing engineering

See [scope, observed setup and activation checklist](../../docs/research/2026-12-09-trusted-publishing-engineering.md).
No command here publishes, signs, obtains OIDC credentials or changes settings.
`cargo publish` is permitted only with mandatory `--dry-run`; workflow slots
for real release activity are unconditional hard stops, with read-only rights.

- `python3 engineering.py policy`: require the exact reviewed six-file workflow
  inventory, then inspect the three JSON-syntax YAML release workflows. Reject
  secret/variable/token references, unapproved commands and execution contexts.
  Only the core bash default/build environment and preflight step environment
  are permitted; custom shells, hooks, containers, services and runner overrides are rejected.
- `python3 -m unittest discover -s scripts/release -p 'test_*.py' -v`: from repo
  root, positive and adversarial controls; no network or actual publication.
- `known-good`: a GET from static.crates.io, compared with the checked-in fixture.
- `packages --out DIR`: verified dry-run packaging only, exact Rust 1.100.1.
- `binary --out DIR`: current native CLI help/version smoke plus per-binary SBOM;
  requires the existing org tool pin cargo-cyclonedx 0.5.9, installed --locked.
- `freeze --inputs DIR --out DIR`: exact unsigned inventory/checksum assembly.
- `compare --bundle DIR`: checksum/inventory validation and byte-exact repackage,
  with --no-verify (no compilation in this comparison path).
- `audit_setup.py`: read-only provider snapshot, not an activation check. Its
  dated baseline expectations must be reviewed if provider state changes.

The fixture is an unmodified existing workspace dependency archive, copied from
Cargo's cache and checked against main 4bb45d35's Cargo.lock SHA-256 before use.
It is not two independent fresh downloads, an upload candidate, a new runtime
dependency, or part of the published tmats crate. Its Apache-2.0 license is in
the archive. Never regenerate expected bytes from a current server response.

Execution-policy scope is the three release files (`trusted-publishing.yml`,
`build-binaries.yml`, `build-binaries-core.yml`). The directory inventory also
pins `ci.yml`, `on-demand.yml`, `scorecard.yml` and `zizmor.yml` as regular files, but does not
inspect their bodies with the release allowlists: their own reviews/audits still
apply. Any added, removed, renamed or nonregular entry requires a reviewed
inventory update. Reusable release calls are pinned to the two same-commit
paths and their current inputs; the checker cannot delegate to an unchecked
remote workflow. Changes to the allowlisted Python code still require review;
these regression controls are not a sandbox for arbitrary source changes.

The per-change plain-library WASM compile job remains in `ci.yml`; full WASI
execution and copy timing are manual jobs in `on-demand.yml`. The seven-file
inventory includes that reviewed new file; the three-file release execution
allowlists are unchanged. Wasmtime remains hash-pinned and verified before
execution. Manual job names cannot collide with required CI contexts, and CI
has no workflow_dispatch trigger or dispatch-skip guards. This adds no
publishing capability.
