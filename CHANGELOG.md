# Changelog

All notable changes to the `irig106-tmats` library and the `tmats` CLI
(`irig106-tmats-cli`) are recorded here. Both crates are released together at
the same version (see `docs/RELEASING.md`); each entry says whether it
affects the library, the CLI, or both.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

Nothing has been released from this repository yet beyond the crates.io name
placeholders `irig106-tmats` 0.0.1 and 0.0.2 (0.0.2, published 2026-09-25,
corrects the placeholder's repository link). The original implementation was a
prototype, preserved at the git tag `prototype-0`; the project is being
rebuilt documentation first (`docs/ROADMAP.md`).

### Changed

- Library: before the first 0.1.0 release, `TmatsDocument::write_to` now
  returns the original `Interrupted` immediately instead of automatically
  retrying it (owner option C, ADR-0045). Legal short writes still complete;
  callers own retry and bytes already accepted by the sink are not rolled back.
  Zero progress returns `WriteZero`; over-reported counts return `InvalidData`.

- Library: the public core Host's private producer retains registry-independent
  structural assessment versions on frozen revisions. Exactly 38 prepaid slots
  per owner and incoming-only cache controls increase admission/owner charges;
  previous exact headroom can newly return `BudgetExhausted`. Registry-based
  field assessment stays unavailable; no public API changes.

- Library: the public core Host's private producer now freezes immutable byte
  revisions at a new seal or accepted terminal. Inventoried descriptor/staging controls grow
  Host admission and owner charges; a caller at the previous exact headroom
  may newly receive `BudgetExhausted`. The public Host API and the existing
  `CoreSetupCandidate` and flat sequence routes are unchanged.

- Library: compact physical frames to three usize words and pre-count metadata
  for one fallible reservation; no aggregate memory bound is implied.

- Both: virtual workspace layout, with the library in `crates/irig106-tmats`
  and the CLI in `apps/irig106-tmats-cli`, still version 0.1.0 in lockstep.
- CLI: existing help/version scaffold moved behind reusable `run()` with
  caller-owned arguments/output sinks and a thin executable.

### Removed

- Library: incorrect prototype implementation, tests, generated registry,
  benchmark and fuzz harness; history remains at `prototype-0`.
- Both: Criterion and all other third-party dependencies; the workspace now
  contains only the two crate skeletons.

### Added

- Library: additive `core_host` API for actual-reader, source-bound multi-channel
  setup routing, strict paged text/maps/frames, qualified time-seal findings,
  receipt summaries and retirement visibility. Host and borrowed views are
  Send + Sync; premises resolve once and one input attaches per Host. Use
  CoreSetupCandidate for supplied/unqualified single-channel diagnostics; its
  signatures/behavior and the flat routes remain unchanged, with no migration
  required. No Complete/governing/usable-record or cross-file-continuity claim.
  The implementation carries the same-PR whole-host alloc/alloc_zeroed/realloc
  gate; release still requires all documented 0.1 obligations.

- Library: ledger-backed document admission with metadata preflight, actual
  capacity reconciliation and reservation rollback; explicit caller retry and
  externally synchronized thread-sharing contract.

- Library: owner-selected 512 MiB configurable aggregate ledger with checked
  all-or-nothing charge refusal and explicit release/retry; actual document
  and assembler charging integration remains separate.

- Library: checked document source/metadata capacity inventory for budget-model
  review; aggregate charging and enforcement remain separate work.

- Library: retained ordered physical item spans beside the owned source buffer;
  raw-item enumeration borrows metadata without rescanning or allocation.

- Library: allocation-free per-name collection of every located noncanonical
  index-spelling information notice, preserving source order and duplicates.

- Library: explicit whole-name pattern matching with borrowed segment-attached
  indices, canonical structural equality/hash and fallible metadata capture.

- Library: caller-selected index-token spelling notices on original spans
  and checked optional u64 conversion, separate from string identity/hash.

- Library: borrowed decimal-index tokens with raw spans, projected offsets
  and canonical-string equality/hash, without integer conversion.

- Library: baseline group-identifier recognition with original spelling and
  unknown names retained; group identity does not validate the remaining name.

- Library: whole-name standalone COMMENT recognition after guarded name
  projection, preserving raw bytes and independent findings.

- Library: borrowed raw item/field views and explicit lossy UTF-8/Latin-1
  diagnostic display decoding, preserving source bytes and all candidates.

- Library: raw non-ASCII run locations outside a recognized leading marker,
  including malformed/non-field material, without decoding or byte changes.

- Library: internal-name omission and per-field NUL information notices with
  complete exact source locations, independently of projection refusal.

- Library: raw-backed code-name/text projections with original byte offsets,
  control omission, name-only edge-space trimming and marker/high-byte guards.

- Library: typed INT-037 unsupported leading-marker guard with original
  signature spans; no padding skip, decoding or positive validity claim.

- Library: located missing-colon/terminator and empty-name framing findings,
  merged empty/layout-run information notices and silent EOF layout retention.

- Library: borrowed literal framing regions with raw name/value/delimiter
  spans and bounded cursor progress, without findings or semantic lookup.

- Library: byte-only ASCII case-insensitive equality, with no trimming or
  character/field interpretation.

- Library: unedited source replay through a caller-supplied writer, with
  byte-exact output and observable partial-write/output failures.

- Library: owned source-only `TmatsDocument` storage with fallible copying
  and borrowed raw ranges. Both libraries now forbid unsafe code.

- Library: checked `Span` construction and borrowed raw-byte access, with
  integer-boundary, shorter-source and bounded interval tests.

- Both: a Cargo workspace releasing the library and the CLI in lockstep —
  one version in `[workspace.package]`, the CLI pinned to the library with an
  exact `=X.Y.Z` requirement, and tests that fail if either drifts.
- CLI: the `irig106-tmats-cli` crate with the `tmats` binary as a scaffold:
  `--version` reports both the CLI and library versions, `--help` points at
  the planned commands; no commands are implemented yet.
- Library: `VERSION`, the crate version as a constant.
- Continuous integration: tests on Linux, Windows, and macOS, the MSRV check,
  clippy and rustdoc with warnings denied, formatting, and a workspace publish
  dry run.
