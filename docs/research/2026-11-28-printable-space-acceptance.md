# Printable space acceptance — 2026-11-28

Coordinator acceptance (2026-11-28; not an owner sign-off), verbatim:

> SP-as-printable per RFC 20 is accepted (it matches INT-036's citation).

This confirms the existing INT-036/READ-017 reading implemented and
independently approved in #115 at eaa95c4: ASCII printable neighbours include
SP (20–7E), inside the trimmed name window. RFC 20 sections 2/4.1/4.2 are
already cited by INT-036. No code predicate changes: name-edge layout stays
silent, internal SP remains, and NUL notices remain independent. This does
not choose wire codes, message wording or report ordering.
