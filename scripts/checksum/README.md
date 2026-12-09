# Checksum qualification tools (option C)

No Rust SHA-256 or flex port. `oracle.py` is an independent mathematical
qualification model, not production code and not a source preparer substitute.
Only CI may execute the pinned upstream C. Source/pin/runtime/output acceptance
lives in `qualify_reference.py`; no upstream source is vendored or patched.

`generate_vectors.py` creates literal fixtures **before** any checksum kernel.
It never imports/builds the crate or invokes Cargo/rustc. It refuses to overwrite
an existing manifest. SHA expectations use OpenSSL and a separately proven GNU
gnulib `sha256sum`: the installed binary matches the official Debian package;
the published buildinfo matches that package and has no libssl-dev/static
crypto development package. `readelf` confirms no dynamic crypto link. The
published record and source control hash are retained in backend provenance;
no local reproducible-build or PGP-signature validation is claimed.

The input/source files are fetched by immutable URL/hash. FIPS/NIST hashes and
original irig106lib commit/files are in `oracle.py` and the fixed manifest.
`SHA256ShortMsg.rsp` is copied byte for byte from the pinned ZIP. The 65-byte
sample is tool-generated, not a NIST ShortMsg case. Domain intervals are hand
annotations; they do not prove a G\\SHA item or checksum eligibility.

Every result is Calculated (raw, with source/options identity) or Refused with
Unavailable and its cause. A qualification job can fail without presenting a
semantic Mismatch/Failed checksum. DATA/secondary integrity, Format 4 and
registry/SHA prerequisites are never consumed or promoted by these tools.

Every one of the 13 compiled upstream files is SHA-256-verified before each
compiler invocation. The non-system dependency file must then equal that set
plus the current wrapper, including sensitivity builds. Source corruption or
a newly reached header fails closed. The dedicated CI job has no repository
permissions and runs no Rust tests after the reference. Children get only PATH
and LC_ALL=C. Python-only JSON/RSP artifacts are excluded from Cargo packaging;
`domains.tsv` remains shipped for the real Rust tests.

Dependency discovery also runs before the real build: `gcc -M` uses the same
profile/preprocessor flags, and its dependency set must pass the exact closure
check. The existing `-MD` post-build check remains independent. An extra-include
CI probe asserts refusal with neither a binary nor a build dependency file;
removing preflight validation is killed by the compiler-spy Python control.
