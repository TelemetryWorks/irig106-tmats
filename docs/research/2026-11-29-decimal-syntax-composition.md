# Decimal local syntax composition

Authority: owner-approved INT-041/055 and their owner-accepted #90/#96 analyses.
INT-041 cites 106-24R1 Chapter 9 §9.4.2 p. 9-2 for intentional blanks and guards
five-state resolution; INT-055's 2026-11-25 Option A supplies raw decimal grammar
and its explicit uniform leading-blank exception. This slice adds no table code,
range, representation dispatch, interpretation or owner decision.

`RawDecimalRead::classify_syntax` consumes an existing raw read. Digits remain
an unchanged RawDecimalToken. NoToken becomes local Unavailable exactly when
LeadingBlank is its only reason. Any independent proved defect gives local
Invalid, even with leading SP: empty, too many digits before zero stripping,
control, sign, other nondigit or high byte. The entire original evidence remains
available, including its prefix, reason locations, representation tag and count.
All-SP has only the blank guard; an empty present value is Invalid, not absence.

The method inspects seven metadata slots, never the source, with no allocation,
copy of payload, ledger mutation, trim or repair. It moves tokens/evidence;
borrowed raw/canonical pointers and noncanonical warning remain unchanged. Guard
errors remain outside the raw read, before classification. Debug transitively
uses the existing bounded metadata-only implementations.

DecimalSyntax is a LOCAL syntax decision, not the supported-field five-state
result or a sixth value state. Digits does not yield Explicit before reviewed
range/enum, multiplicity, basis and record-use checks. Unavailable is not Missing
or permission to default; Invalid here proves only local decimal syntax failure.
Callers must select a reviewed decimal representation first: this cannot classify
unknown definitions or binary/float/hex/text/code-name-index data. The host tag
is not evidence that dispatch/basis was reviewed. Other INT-041 unavailable or
Ambiguous causes remain separate. No registry row activates; #157 stays held.
Retained result/control storage still needs aggregate owner accounting.

## Verification

Four tests use literal unavailable/invalid tables for both host representation
tags, original nonzero spans, every raw control and high byte at three positions
following SP, token pointer/warning preservation and refusal guards. Reasons are
compared unchanged before/after classification. Five compiled local mutants
were killed: blank hiding other failures, blank-only forced Invalid, all failures
forced unavailable, inverted precedence and controls treated as leading blank.
These are maintainer stable-aarch64 probes, not independent review or intensive
completion. No new L3 marker: full dispatch/exclusion/effective field coverage is
still absent. Requirements stay 26/487.
