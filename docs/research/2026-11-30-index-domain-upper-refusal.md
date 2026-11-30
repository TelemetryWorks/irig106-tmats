# Typed enum-tagged upper-bound refusal

API refinement suggested by the #190 independent review and relayed coordinator
(2026-11-30): consider a typed refusal for an enum-tagged upper bound, like #165.
This slice implements that request-validation boundary. It is a maintainer API
choice, not a new owner interpretation, standard rule or field-invalid verdict.

Authority and existing behavior: INT-055 distinguishes host-selected numeric
representations, #165 check_membership already returns RepresentationMismatch
for a wrong request tag, and #190 retains arbitrary-length INT-038 index groups
against a lexical raw mathematical upper bound under INT-040. Indexed-entry
context is 106-24R1 Ch9 §9.5.1 a pp.9-5–6; the approved
[index/counter analysis](2026-11-28-index-duplicate-counter-development-analysis.md)
(#86 3a1b590) still governs the separate semantic checks.

positive_domain_groups now returns Result<iterator, IndexDomainRequestError>.
Require DecimalInteger before constructing the cursor, else return
RepresentationMismatch { actual }. The error is independent of inventory
contents, including empty/zero-only input and whether any comparison would be
Within or Above. Never return an empty success for a wrong request. No source
inspection/reparse, ledger mutation, allocation or data traversal precedes it.
After this guard, all #190 group/identity/domain behavior remains the same.

This narrows #190's API policy that accepted both raw numeric tags. It does not
change RawDecimalToken construction, check_range, check_membership or local
field classification. An enum token remains readable with its raw/canonical
bytes, representation and warning unchanged; refusing it here never makes its
field Invalid. Likewise an accepted DecimalInteger request proves no usable
counter, legal N, reviewed rule/basis, applicability, scope/record eligibility,
complete membership/coverage or pass. Zero/excess groups still remain visible;
N=0 still means only the mathematical empty positive domain.

No registry activation, owner comparison artifact/hash, dependency, CI job-name
or L3 acceptance change. Caller retention and all other memory-A/resource limits
stay as #190. Update its current behavior notes to distinguish the reviewed
historical two-tag policy from this explicit request refusal.

Tests specified before implementation: wrong-tag refusal over empty, zero-only,
within-only and mixed repeated/wide groups; raw bounds 0, 02 and 9999999999;
exact typed error/Debug, raw/canonical pointers, warnings/spans/source/ledger
unchanged; same source with DecimalInteger still succeeds with old relations;
enum token remains usable with its independent numeric code/range mechanisms.
All #190 fixtures remain, with successful requests explicitly unwrapped. No
new interpretation is claimed and no L3 marker is added.

## Local verification

All eight focused fixtures pass, including the new request/refusal fixture and
all prior successful DecimalInteger relations. All 444 workspace tests pass;
formatting, Clippy/rustdoc with warnings denied, trace drift and diff checks pass.
Coverage remains 28/487. Raw decimal/local-field modules, registry comparison
artifacts/hashes, dependencies and CI job names are unchanged.

Six compiled mutation probes are killed: remove/invert the tag guard, bypass it
for an empty inventory, bypass it for a zero upper, bypass it for single-digit
enum values, or report DecimalInteger instead of the supplied enum tag. Source
was restored afterward. Prior mathematical relation tests still run; no full
counter, allocator/RSS or whole-reader completion is claimed.
