# Inert trusted-publishing engineering

See [scope, observed setup and activation checklist](../../docs/research/2026-12-09-trusted-publishing-engineering.md).
No command here publishes, signs, obtains OIDC credentials or changes settings.
`cargo publish` is permitted only with mandatory `--dry-run`; workflow slots
for real release activity are unconditional hard stops, with read-only rights.

- `python3 engineering.py policy`: inspect all three JSON-syntax YAML workflows;
  reject workflow-wide secret/token references and every unapproved shell command.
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
