# Private frozen replay qualification

`mutation_probes.py --output /tmp/replay-probes` is an explicit maintenance
run, not a CI task. It edits exactly one matched site, runs three separate
nonzero scopes, restores the source in `finally`, and records the actual kills.
The library command is filtered to `replay_`; integration is filtered to the
`paged_replay` binary; doctests are unfiltered in a third command. No C reference
is compiled or executed. Each command owns its process group and has a default
180-second timeout, including any test-created Cargo/rustc/binary children.

Run with a clean source baseline and one heavy task at a time. A compile failure
is rejected as an invalid mutant, not counted as behavioral evidence. The
checked-in `evidence/report.json` records the acceptance run; full diagnostic
logs stay in the selected temporary output directory. The implementation record
at `docs/research/2026-12-09-paged-lossless-replay.md` gives scope limits and the
literal independent oracles. Re-run from restored sources before committing.

`review_mutants.py --output /tmp/replay-review-probes` is the focused #291 delta
qualification. It pins delayed oversize, an allocation/counter-free Ambiguous
refusal and one Interrupted retry, with a separate isolated single-test kill
for each. C05 adds only a temporary constant-time accessor inside the actual
History module and restores it along with the defect. `evidence/review-report.json`
records these runs separately from the original 48-mutant submission report.
