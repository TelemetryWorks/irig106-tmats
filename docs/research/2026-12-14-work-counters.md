# Work-counter reference and maintenance freeze

Source baseline: main `04ee95ae` (#302 merge). This is a reference to existing
code and assertions, not a new work allowance, requirement, benchmark result or
release-readiness claim. The [owner's counter freeze](2026-12-13-cli-practicality-audit.md#freeze-c--work-counters)
is dated 2026-12-14 and was relayed by the coordinator on 2026-12-15.

## Scope, units and non-test builds

[work_counter.rs][counter] is private (`mod work_counter` in [lib.rs][lib]).
Its thread-local Cells and audit/lookup guard types exist only under
`cfg(test)`. A test takes before/after deltas on the SAME thread; counters are
cumulative, not reset per packet. No global cross-thread sum is implied.
Adjacent cfg(test) thread-local counters are **outside Freeze C's scope**:
[checksum_domain.rs][checksum-domain] `QUERIES` / `query_count()`,
[replay.rs][replay] `QUERIES` / `query_count()`, and
[setup_sequence.rs][sequence] `SLOT_MOVES` (the adoption, mapped-pair and
mapped-receipt header-move counts). Their existing query/copy contracts remain
separate; this page is not an inventory of every test instrument in the crate.

The work_counter ledgers count specific visits, bytes or publications, not CPU instructions, wall
time, allocations or semantic validity. Oracle enumeration belongs outside the
measured interval: even a test's read of stored owners can increment PAGES.

`input`, `pages`, `freeze_steps`, `assessment_check`, `assessment_steps` and
`assessment_byte` retain private non-test no-op shims. Their counter statements
are cfg-elided; non-test raw/page/input readers return zero. Catalog, freeze
and assessment readers/guards, commit/write hooks and all TLS state are
cfg(test)-only. The local `paged_slots::Work.steps` and phase `Work` fields
are also cfg(test)-only: their non-test structs have no counter storage.
Thus there is no non-test counter state, counter update, audit allocation or
public hook; optimized builds eliminate the empty shims. This is source-level
cfg evidence, not a promise about debug symbols or every unoptimized call-site
instruction. No instrumentation field is added to Host/Owner or its budget.

Subtotals overlap. In particular, CATALOG attributes real page work plus a
Store-access unit, and FREEZE/ASSESSMENT attribute raw+page work inside their
scopes. Do NOT add them to INPUT+PAGES as if they were disjoint. Each isolates
a different no-history-scan obligation. The phase Work.inputs value already
includes input_count()'s page term. Whole-route tests use its other fields as
`aux` and check raw/page subtotals separately.

## Stored counters and guards

All names in this table are from [work_counter.rs][counter].

| State / accessor | Unit and increment | Meaning / window |
| --- | --- | --- |
| INPUT / `raw_count()` | `input(n)` adds n | Raw source/control visits and copied/visited bytes at the sites below; a mixed visit ledger, not a byte-only total. |
| PAGES / `page_count()` | `pages(n)` adds n | Actual counted radix/index/split steps, plus the catalog's fixed locator/queue steps. |
| `input_count()` | No own Cell; checked INPUT + PAGES | Aggregate used by real phase wrappers and scope guards. |
| CATALOG / `catalog_count()` | `catalog(n)` adds n | Locator/queue steps, and real Store access + lookup cost; never the whole active-owner phase/index pass. |
| `CatalogLookup` | Drop adds `1 + ΔPAGES` to CATALOG | One actual Store link read/write and the lookup it performed. It brackets the access, including unwind; ordinary `Transaction::source` reads are not automatically catalog work. |
| FREEZE / `freeze_count()` | `freeze_steps(n)` adds n | Scalar descriptor construction/validation/publication plus any raw/page work actually delegated by those operations. |
| `FreezeLookup` | Drop adds `Δinput_count()` to FREEZE | Around **each** prepare, validate AND post-commit publish. A rescan at publication cannot escape into the general phase allowance. |
| COMMITS | `committed()` adds one | Successful `BudgetReservation::commit` or `commit_replacing`; includes unrelated successes outside an audit, so use the audit delta. |
| WRITES | `freeze_written()` adds one | Actual frozen-descriptor store publication, not a plan count or first query. |
| WINDOW | `FreezeAudit::start()` stores current COMMITS | A single per-thread audit may be active. Nested start asserts. Finish or Drop clears it, including unwind. |
| BAD_ORDER | Start clears; either write hook sets true if current COMMITS != start + 1 | Observes a write before/after anything other than the single enclosing successful commit. No active window means no ordering verdict. This observer does not roll back writes. |
| `FreezeAudit` | Saves FREEZE, WRITES, COMMITS | `finish()` returns `(Δfreeze_work, Δdescriptor_writes, Δcommits, bad_order)`, then closes WINDOW. It does **not** return snapshot writes. |
| ASSESSMENT_CHECK / `assessment_counts().0` | `assessment_check(n)` | Fixed current-fact relevance comparisons on visited targets, changed or unchanged. |
| `AssessmentCheckLookup` | Drop adds `Δinput_count()` to ASSESSMENT_CHECK | Covers the relevance phase of Prepared::prepare. It is dropped before changed-target snapshot work starts. |
| ASSESSMENT / `assessment_counts().1` | `assessment_steps(n)` | Snapshot prepare/validate/publish work for changed targets ONLY. |
| `AssessmentLookup` | Drop adds `Δinput_count()` to ASSESSMENT | Covers each of those three stages, including post-commit publication; no visited/history allowance. |
| ASSESSMENT_WRITES / `assessment_counts().2` | `assessment_written()` adds one | Actual snapshot slot + current-count publication. Uses WINDOW/BAD_ORDER too; the independent evidence oracle supplies the expected changed-owner count. |
| ASSESSMENT_BYTES / `assessment_bytes()` | `assessment_byte()` adds one | Incoming-byte structural cache transitions in the frame continuation; no re-reading retained bytes to build an assessment. |

The counters normally use checked arithmetic; commit/write Cells use ordinary
addition in tests. Their finite test fixtures, rather than an arbitrary-length
production telemetry API, bound the arithmetic. No reset, persistence, public
inspection API or new counter kind is authorized.

## Real increment sites

These are **existing production paths with cfg-gated observers**, not test-only
surrogate loops. Function names identify the sites; follow the file links to
review actual loop placement. The local Work.step producers are listed too,
because forwarding a made-up lookup cost would invalidate PAGES.

| Source | Increment placement |
| --- | --- |
| [setup_data.rs][setup-data] | Format1Data::new: one INPUT per DATA span checked and one per scalar prefix byte read; text_spans: one per source span considered (empty/prefix-only spans included). |
| [core_source.rs][core-source] | CorePacketSource::data_spans: INPUT per yielded DATA span. |
| [source_observation.rs][source-observation] | read_setup_spans: INPUT per original span visited. |
| [record_inputs.rs][record-inputs] | profile: INPUT per marker-profile row inspected; read_prefix: INPUT per source span inspected. |
| [setup_layout.rs][layout] | select_uncached: INPUT per premise on the unsupported scan and per later premise on the consistency scan. Cached resolution performs neither scan. |
| [owned_setup.rs][owned] | copy_text: INPUT += piece.len() immediately beside the real owned-text copy. |
| [setup_provenance.rs][provenance] | Free functions validate and build: INPUT at actual provenance-input and source-piece visits. |
| [core_evidence.rs][core-evidence] | copy_for_prepaid_slot_after_commit: one INPUT per real evidence copy. |
| [producer_delivery.rs][delivery] | read_access, project, try_append, try_observe, try_terminal and permit_core_retry: one INPUT per entry-point/control visit. |
| [sequence_framing/kernel.rs][frame-kernel] | State::feed: one INPUT per byte processed by the real literal framing transition. |
| [mapped.rs][mapped] | validate_source: INPUT for every pair/receipt examined and its final scalar check. |
| [mapped/inputs.rs][inputs] | InputCounts::count: INPUT for DATA spans and text pieces; exact_buffer: INPUT for each source piece copied into the prepared descriptor buffer. |
| [mapped/payload.rs][payload] | check_core_text: INPUT in the source-piece, provenance-input and logical DATA-span validation loops. |
| [mapped/kernel.rs][kernel] | no_text: INPUT on each provenance input used by the reduction. |
| [mapped/phase.rs][phase] | Scratch::drop: INPUT per scratch slot cleared. append_checked: INPUT at the actual pair source walk used for capture. append/observe/observe_unavailable_unknown bracket the real operation with input_count deltas into Work.inputs. |
| [phase/recipient.rs][recipient] | text, observe_with, validate and apply: INPUT at recipient/context or destination validation/publication visits. |
| [phase/dynamic.rs][dynamic] | inherit: INPUT per inherited item; page_work forwards actual PageWork.steps to PAGES. Its dispatch/unknown/terminal wrappers collect phase Work.inputs. |
| [mapped/strict.rs][strict] | track forwards actual PageWork.steps to PAGES after get/get_mut and other strict store operations. |
| [paged_slots.rs][slots], [paged_slots/batch.rs][batch], [paged_slots/split.rs][split], [active_index.rs][index] | Work::step at actual page-count planning, generated batch tree construction/lookup/install, radix lookup, prepare/validate/apply, split path/binding and active-index traversal/mutation visits; all use the same paged_slots::Work. The adapter forwards accumulated steps, not a history-length estimate. |
| [paged.rs][paged] | Both PagedSlots<Owner> and SplitLinks Store::links/write bracket the real access in CatalogLookup. Producer dispatch/unknown/terminal wrappers collect Work.inputs. |
| [retirement/locator.rs][locator] | step adds one CATALOG and one PAGES at actual locator planning, path validation and application visits. |
| [retirement/queues.rs][queues] | step adds one CATALOG and one PAGES at actual queue/cursor/transaction visits. The primitive PagedSlots<Links> Store::links/write use CatalogLookup plus actual PageWork.steps, matching the producer adapter. |
| [strict/revision.rs][freeze] | facts: FREEZE += 4; stores: += 3; FreezePlan::prepare: += 2; validate: += 3; publish: += 1, followed by freeze_written AFTER c.frozen is stored. All three stages have FreezeLookup. |
| [mapped/framed.rs][framed] | Frozen frame metadata: frozen_facts adds three FREEZE units; continuation feed adds one ASSESSMENT_BYTES per incoming byte. plan_core also adds INPUT per real source-span iteration. |
| [paged/assessment.rs][assessment] | Prepared::prepare adds 12 ASSESSMENT_CHECK units, with AssessmentCheckLookup. Only a changed key enters AssessmentLookup and adds one ASSESSMENT. validate and publish each add one under their own guard. publish calls assessment_written AFTER installing slot and current count. |
| [budget.rs][budget] | Successful commit_replacing and commit call committed after ledger publication. Refused attempts do not call it. |
| [paged/revision.rs][revision] | Cursor::next: INPUT += 1 + fragment length per traversed pair, empty pair included; Ranges::next: INPUT += clipped length. These explicit query costs must not occur inside delivery. |
| [host/views.rs][views], [host/readings.rs][readings] | Evidence::findings: one INPUT per candidate in Finding::ALL tested by the filter, not just each retained finding. Free project: 32 INPUT units for result-array initialization and one per Reading put into it. Return enumeration is inside the public-route work window. |

The primitive `Work::step` locations are: paged_slots.rs `counts`,
`plan_append`, `prepare_with` (branch/leaf construction), `get_counted`,
`get_mut_counted`, `validate_receiver`, `apply`, `chain` and `insert`;
split.rs `split`, `divide`, `push`, `get_mut`, `descend`, `get` and `read_rest`;
active_index.rs `spot`, `validate_chain`, iterator `next`, batch `apply` and
batch-guard `drop`. In [paged_slots/batch.rs][batch], the step sites are
`plan_batch` (one), `prepare_generated_with` (five), `install` (three), `tree`
(four), `existing` (four), `generated` (two), `validate_receiver` (two), `apply`
(two), `height_for` (one), `new_branch` (one) and `read` (one). These are source
sites, not a constant invocation cost: loops may visit a site repeatedly.
[framed.rs][framed] calls `plan_batch` and `prepare_generated` on the real
incoming frame path; these batch steps therefore feed FRAME's local
PageWork.steps delta. Preserve them when refactoring the loops.

### Phase-local Work fields

[phase.rs][phase] defines `targets`, `roles`, `validations`, `captures`,
`publications` and `inputs`, all cfg(test). `total()` sums those six fields.
`target()` is called by Bank target loops and the dynamic/paged activation,
append and no-text target loops. `role()` counts each entry inspected in
Plan::reduce's marker-role condition array (including false conditions). `validate()` counts Plan::validate,
CapturePlan::validate and Bank final target/source validations. `capture()`
marks an actual prepared capture; `publish()` marks Plan::publish. See the
actual methods in phase.rs and their calls in [dynamic.rs][dynamic] and
[paged.rs][paged]. These are visits, not counts of unique records or unique
witnesses. Inputs are collected around real operations, including refusal.

## Bounds and test readers

The following are the assertions ALREADY in the code. They are not new
production limits. `L = usize::BITS / 4 + 1`. Write `u` for 0/1 new owner,
`m` for incoming text bytes, `d` for DATA spans, `p` for text source pieces,
`t` for incoming frames, `B` for uncached caller premises, `a` for active targets,
`r` for changed pending links,
`k` for newly armed links, `f` for independently derived freeze targets, and
`c`/`v` for independently derived changed/visited assessment targets. Values
come from the source fixture or lifecycle/evidence oracle, not a counter's
own measured total. Oracle scans must finish before taking the relevant delta.

| Gate key | Existing assertion and its reader/helper |
| --- | --- |
| RAW | [paged.rs raw_bound][paged]: `(8+u)m + 40d + 12p + 40(B+1) + 4o + 64`, with o supplied visited targets. The Host delivery helpers pass the fixed cached-binding allowance 1, not the caller premise count; premise admission is separate. |
| PAGE | [paged.rs page_bound][paged]: `(32L+48)(o+1) + text*(112L+104+t*(2L+8)) + u*(60L+64)`. |
| CAT | [paged/tests.rs catalog_bound][paged-tests]: `32+16u + r*(29*(3L+4)+16) + k*(28*(L+2)+14)`. No active-owner, total pending-Q or archived-record term. |
| DISPATCH | [paged/tests.rs dispatch][paged-tests]: RAW(m,d,p,a+r+1,1,u); PAGES <= PAGE(t,a+r+1,text,u)+(12L+20)a+CAT; aux <= `20*(a+r+3)`; FREEZE == `26*f`, writes == f, no bad order, exactly one commit if f>0. Incoming structural-cache bytes <= `(3+u)*m`. The shared assessment check below also runs. |
| SCOPED | scoped_counted_packet in [paged tests][paged-tests] adds <=8 raw ingress units to DISPATCH and checks snapshot work == `3*(r+k)`, snapshot writes == r+k, relevance <=`12*(a+r+1)`. scoped_counted_unknown uses m=d=p=t=k=u=0, changed snapshots r and same <=8 ingress allowance. |
| CAT-ONLY | checked_catalog_delivery in [paged tests][paged-tests] asserts `r+k <= ΔCATALOG <= CAT`. It includes returned events/late changes where applicable; no implicit replay/checksum query is permitted. |
| FREEZE | [revision/tests.rs audit][freeze-tests]: work == `26*f` and <= `ceil(26/(L+1))*f*(L+1)`; writes==f, !bad_order and one commit if f>0. No boundary means work/writes zero. Long histories must give identical tuples. |
| SNAPSHOT | [assessment/tests.rs check][assessment-tests]: work==`3*c`, snapshot writes==c, relevance<=`12*v`, !bad_order, one commit if c>0; versions/current/supersession checked from independent evidence before the first query. Unchanged targets contribute zero snapshot work. |
| REFUSAL | [freeze][freeze-tests] and [assessment][assessment-tests] tamper/unwind cases: zero descriptor writes and commits, !bad_order, unchanged snapshots/inventory and same Pending source/ordinal; assessment write count unchanged. Failed preparation work itself is not asserted to be zero. |
| ARM | [retirement/tests.rs Driver::add][retirement-tests]: ΔPAGES <= `26*(L+1)+8`. |
| RETIRE | retirement/tests.rs measured: ΔPAGES <= `12+r*(29*(L+1)+16)`, with independent selected-count/returned-count equality and ledger inventory equality. |
| COMPOSE | composed_arms_are_bounded_without_a_pending_or_archive_term: ΔPAGES <= `12+k*(28*(L+1)+14)`. |
| LOCATOR | [locator/tests.rs][locator-tests] all_u16_channels_keep_exact_newest_and_constant_path_work: <=24 page steps around plan/prepare/install and lookup; the six selected final cell lookups together cost exactly18. |
| PUBLIC | [host/tests.rs sample][host-tests]: RAW +8+`32*(32+64)*(a+r+2)`; PAGE +`(12L+20)a+CAT+32*8*(L+1)*(a+r+2)`; CAT unchanged. Includes every returned public view, not just delivery. Static-Q zero-change maxima must equal across scales. |
| FRAME | [framed/tests.rs copy_and_frame_measured][framed-tests] reads `ΔPageWork.steps + Δinput_count()`. Tiny appends <=`128*(1+d+p+2L)`; multi-frame cases <=`128*(m+d+p+(t+1)*L)`; descriptor seams <=`128*(m+d+p+2L)` and >d. Other framing tests call the helper but discard its returned work; they assert byte/map/cache/atomicity, not a numeric work bound. |
| CHECKSUM-QUERY | [revision/checksum/tests.rs][checksum-tests]: seam route raw==m+4, pages<=`4L`, chunks<=4, transitions<=5, bytes==m. Other-owner/history sample exactly raw=17, pages=2, chunks=1, bytes=16, transitions=2; equal across archive lengths. |
| REPLAY-QUERY | [revision/replay/tests.rs replay][replay-tests]: raw==selected M + pair_count, pages<=pair_count*L, accepted==M, no empty write/flush; long-other-owner sample exactly (raw,pages,calls)=(5,2,4). Radix seams reuse the same selected-source bounds. |

### Direct and shared readers by test suite

A named test below uses the indicated shared helper/gate whenever it invokes
that path, not necessarily on every packet in its setup. It may also assert
semantic/atomicity/ledger properties. This distinction matters: the presence
of a counter read alone is not evidence of an extra numeric bound. The
following tables include the direct readers and the local tests exercising
the shared readers; helpers called from other suites retain their own gate.

#### setup_sequence/mapped/phase/tests.rs

Source: [phase-tests][phase-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `all_target_zero_headroom_publication_is_atomic_at_the_last_target` | captures=1, targets=2, roles=24, publications=2. |
| `no_text_work_stays_bounded_and_buffers_do_not_grow_over_sustained_floods` | Work.total <= 2*32+64. |
| `after_seal_nonsetup_and_setup_typed_events_stay_prepaid_and_cannot_rejoin` | Work.total <=96. |
| `resolved_receipt_and_packet_evidence_remain_original_after_release` | Work.total <256. |
| `assembled_retention_can_exceed_pool_and_survives_reader_drop` | Work.total <=32+128*(m+d+B+1). |
| `constant_phase_work_and_total_linear_real_slot_moves_hold_as_text_grows` | Work.total <256, constant across history; exact ordinary cost 9+2*12. |
| `an_update_has_no_marker_history_before_its_actual_first_text_admission` | captures=0 on the pretext no-capture path. |
| `actual_target_and_premise_visits_follow_the_configured_linear_bound` | inputs > B for uncached context; target/validation/publication=4. Total <=32*4+128*(4+2+B+1) on no-text and <=32*4+128*(10+2+B+1) on incoming text. |
| `context_local_pretext_and_no_text_summary_work_stay_prepaid_at_zero_headroom` | Work.total <128. |

#### setup_sequence/mapped/phase/dynamic/tests.rs

Source: [dynamic-tests][dynamic-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `real_source_activates_257_paged_owners_with_exact_peaks_and_bounded_work` | Work.total <=64*(current+1+(300+PREFIX_CONTROLS+300+1)*L). |
| `current_work_is_independent_of_previous_text_and_no_text_flood_grows_nothing` | Work.total equal for different old histories; retained inventories unchanged through the flood. |

#### setup_sequence/mapped/phase/paged/tests.rs

Source: [paged-tests][paged-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `complete_named_controls_and_paged_backings_are_charged_once` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `strict_tiny_appends_have_a_per_append_bound_independent_of_all_old_inventories` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `one_packet_installs_many_frame_roots_with_a_derived_byte_pass_bound` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `strict_real_reader_traces_match_the_shared_offline_interval_oracle` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `no_text_and_unknown_floods_grow_no_pair_receipt_frame_or_owner_directory` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. Direct no_text: Work.total <PAGE(0,1,false,false)+RAW(0,1,0,1,1,false)+60. |
| `outer_owner_and_index_growth_preserve_original_maps_at_radix_boundaries` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `append_and_activation_failures_and_unwind_roll_back_every_target_then_retry` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `strict_actual_new_owner_resolves_the_first_follower_and_hands_off_once` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `complete_peak_precedes_every_factory_at_payload_and_outer_page_boundaries` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `strict_and_flat_share_copy_map_join_and_receipt_results_on_real_packet_seams` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `equal_incoming_work_does_not_depend_on_old_open_suffix_bytes` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. Raw/page tuples equal with old suffixes 4 vs 400000 bytes. |
| `no_text_last_target_refusal_and_unwind_preserve_recipient_and_all_controls` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `two_owner_alternating_appends_stay_bounded_as_other_histories_grow` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `activation_after_two_owners_long_histories_stays_bounded` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `continuation_routes_to_the_newest_owner_on_the_same_channel` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `retirement_source_traces_match_the_nonretiring_reference_at_exact_cuts` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `catalog_real_seals_resolve_only_preexisting_links_and_unknown_marks_once` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `catalog_locator_slack_is_in_the_live_text_peak_then_explicit_retry_succeeds` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `catalog_attributed_work_is_q_independent_across_real_producer_paths` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. CAT-ONLY on checked_catalog_delivery calls. |
| `retirement_cut_freezes_only_post_resolution_post_handoff_observation_facets` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `retirement_end_to_end_4096_silent_links_and_65536_deliveries_have_no_archive_work` | SCOPED packet/unknown gates; terminal CAT(q,0,false) and PAGES <=PAGE(0,q+1,false,false)+CAT(q,0,false); fused raw+pages, pages and catalog each <=8. |
| `retirement_reuse_is_free_first_at_live_tail_with_fresh_scoped_coordinates` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `retirement_4096_reuses_after_two_long_histories_keep_work_and_storage_qualified` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `retirement_marker_resolves_old_channel_and_arms_multiple_new_seals_atomically` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `retirement_real_terminal_retires_unsealed_owners_but_pause_and_abandon_do_not` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `retirement_positioned_core_refusal_preserves_all_memberships_and_summaries` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `retirement_newest_logical_owner_routes_past_an_older_still_active_same_channel_owner` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |
| `retirement_append_reports_the_distinct_retired_summary_recipient_before_handoff` | DISPATCH (including SNAPSHOT) on its shared dispatch calls. |

#### setup_sequence/mapped/phase/paged/retirement/tests.rs

Source: [retirement-tests][retirement-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `static_4096_links_and_65536_deliveries_have_q_independent_work` | ARM on Driver::add calls; RETIRE on measured calls. |
| `independent_membership_oracle_covers_all_short_selection_traces` | ARM on Driver::add calls; RETIRE on measured calls. |
| `multiple_links_per_channel_newest_locator_and_unknown_before_arm_are_preserved` | ARM on Driver::add calls; topology/atomicity assertions on the other paths, no RETIRE-wrapper numeric assertion. |
| `changed_loan_abort_and_unwind_leave_topology_and_ledger_exact` | ARM on Driver::add calls; RETIRE on measured calls. |
| `stale_runs_and_rearming_resolved_ids_refuse_without_mutation` | ARM on Driver::add calls; topology/atomicity assertions on the other paths, no RETIRE-wrapper numeric assertion. |
| `foreign_equal_runs_and_stores_refuse_and_unselected_output_is_never_replayed` | ARM on Driver::add calls; topology/atomicity assertions on the other paths, no RETIRE-wrapper numeric assertion. |
| `change_install_and_multiple_arms_publish_under_one_commit` | ARM on Driver::add calls; topology/atomicity assertions on the other paths, no RETIRE-wrapper numeric assertion. |
| `composed_abort_last_arm_failure_and_unwind_clear_all_scratch` | ARM on Driver::add calls; topology/atomicity assertions on the other paths, no RETIRE-wrapper numeric assertion. |
| `composed_arms_are_bounded_without_a_pending_or_archive_term` | ARM and COMPOSE. |
| `composed_final_run_and_install_validation_refuse_and_clear_staged_arms` | ARM on Driver::add calls; topology/atomicity assertions on the other paths, no RETIRE-wrapper numeric assertion. |

#### setup_sequence/mapped/phase/paged/retirement/locator/tests.rs

Source: [locator-tests][locator-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `all_u16_channels_keep_exact_newest_and_constant_path_work` | LOCATOR. |

#### setup_sequence/mapped/phase/paged/host/tests.rs

Source: [host-tests][host-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `cached_premise_binding_work_is_constant_in_caller_premise_count` | Admission raw=2*B-1, delivery cost equal for B=1 and B=1024; repeated cached negative selects add zero raw. |
| `public_return_views_at_4096_silent_links_and_65536_deliveries_have_no_archive_term` | PUBLIC; zero-change work equal across Q; terminal CAT(q,0,false). |

#### setup_sequence/mapped/phase/paged/revision/tests.rs

Source: [freeze-tests][freeze-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `freeze_seals_publish_all_descriptors_at_the_boundary_before_any_borrow` | FREEZE (including zero writes for non-boundaries). |
| `freeze_terminal_includes_both_superseded_unsealed_owners_and_empty_pairs` | FREEZE (including zero writes for non-boundaries). |
| `freeze_fragment_seams_have_literal_regions_original_ranges_and_maps` | FREEZE (including zero writes for non-boundaries). |
| `freeze_work_after_long_text_receipt_frame_and_suffix_histories_is_constant` | FREEZE (including zero writes for non-boundaries). |
| `freeze_last_target_refusal_unwind_and_final_snapshot_tampering_are_atomic` | FREEZE on packet/terminal/audit helpers; REFUSAL for failed tamper/unwind attempts. |
| `freeze_foreign_stale_and_equal_empty_receivers_cannot_authorize_a_revision` | FREEZE (including zero writes for non-boundaries). |
| `freeze_low_level_plan_and_final_ready_independently_refuse_frozen_storage` | FREEZE (including zero writes for non-boundaries). |
| `freeze_untrusted_marker_and_unknowns_preserve_bytes_until_a_real_boundary` | FREEZE (including zero writes for non-boundaries). |
| `freeze_encoding_prefix_seams_preserve_raw_regions_maps_and_original_receipt_facts` | FREEZE (including zero writes for non-boundaries). |
| `freeze_original_owner_survives_page_roots_slot_reuse_and_reader_destruction` | FREEZE (including zero writes for non-boundaries). |
| `freeze_paused_scope_and_abandoned_pending_marker_publish_nothing` | FREEZE (including zero writes for non-boundaries). |

#### setup_sequence/mapped/phase/paged/assessment/tests.rs

Source: [assessment-tests][assessment-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `structural_truth_table_preserves_layout_malformed_high_bytes_cuts_and_exact_locations_across_all_seams` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `structural_gap_and_csdw_at_semicolon_are_ambiguous_without_registry_and_cut_stays_fully_blocking` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `cut_plus_preseal_gap_is_not_structural_ambiguity` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `cut_plus_preseal_rccver_change_is_not_structural_ambiguity` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `cut_plus_postseal_gap_is_not_structural_ambiguity` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `cut_plus_postseal_rccver_change_is_not_structural_ambiguity` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `postseal_rccver_change_uses_the_same_first_packet_full_observation` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `preseal_format_only_change_at_semicolon_is_structurally_ambiguous` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `postseal_format_only_change_at_semicolon_is_structurally_ambiguous` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `unavailable_reasons_have_exact_distinct_renderings_and_pending_is_per_item_and_capability` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `immutable_versions_follow_first_roles_uncertainty_resolution_not_summaries_and_keep_negative_first_resolution` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `all_38_physical_slots_and_corrupt_counts_refuse_before_write_without_eviction` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `xml_and_unavailable_format_keep_physical_facts_cuts_and_distinct_reasons` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `last_target_snapshot_tampering_and_unwind_preserve_same_pending_until_one_commit` | SNAPSHOT on packet/unknown/terminal check helpers; REFUSAL for tamper/abort/unwind paths. |
| `each_new_postfreeze_role_bit_independently_requires_a_snapshot` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `initial_and_late_snapshot_work_is_constant_across_long_text_receipt_and_snapshot_histories` | SNAPSHOT; first freeze and first uncertainty cost 3 steps, one initial write; repeated unknowns cost zero snapshot steps across all old-history variants. |
| `continuous_links_on_empty_cut_or_xml_bytes_do_not_become_otherwise_complete_premature_seals` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `unavailable_join_barrier_is_a_separate_version_input_even_with_first_uncertainty` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `equal_foreign_histories_and_same_count_changed_current_payload_refuse_final_validation` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `equal_empty_revisions_on_reused_slots_stay_distinct_and_moving_does_not_rebase_history` | SNAPSHOT on shared helpers; explicit read-only assessment queries leave the entire assessment_counts tuple unchanged. |
| `integrity_failure_does_not_fabricate_a_cut_or_clear_pending_registry` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `negative_or_unavailable_first_resolution_is_retained_without_searching_for_later_success` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |
| `append_and_activation_validate_changed_frozen_targets_on_the_same_pending_before_commit` | SNAPSHOT on packet/unknown/terminal check helpers; REFUSAL for tamper/abort/unwind paths. |
| `readable_ordinary_stop_sequence_proves_a_gap_without_a_setup_join_check_and_is_not_skipped` | SNAPSHOT on its shared check helpers; immutable version/evidence oracle. |

#### setup_sequence/mapped/framed/tests.rs

Source: [framed-tests][framed-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `real_continuation_and_pages_match_unchanged_oracle_for_all_short_partitions` | Shared framing helper reads the delta but this test discards that work value; byte/cache/atomicity checks only. |
| `literal_suffix_and_marker_cache_cross_text_and_csdw_seams_without_old_reads` | Shared framing helper reads the delta but this test discards that work value; byte/cache/atomicity checks only. |
| `sixty_five_thousand_tiny_appends_bound_each_actual_frame_transaction` | FRAME numeric gate. |
| `one_incoming_source_builds_many_frames_across_several_root_levels` | FRAME numeric gate. |
| `real_reader_new_sources_and_many_frame_packet_use_the_same_paged_stage` | FRAME numeric gate. |
| `full_frame_peak_precedes_copy_and_capacity_refusal_leaves_cache_and_pages_exact` | Shared framing helper reads the delta but this test discards that work value; byte/cache/atomicity checks only. |
| `private_new_frame_shape_and_last_frame_error_or_unwind_preserve_old_state` | Shared framing helper reads the delta but this test discards that work value; byte/cache/atomicity checks only. |
| `incoming_source_and_cache_receiver_associations_are_checked_at_prepare_and_finish` | Shared framing helper reads the delta but this test discards that work value; byte/cache/atomicity checks only. |
| `real_reader_flat_wrapper_matches_pre_refactor_scan_and_continuation_after_each_copy` | Shared framing helper reads the delta but this test discards that work value; byte/cache/atomicity checks only. |
| `combined_actual_peak_can_refuse_even_when_retained_output_would_fit` | Shared framing helper reads the delta but this test discards that work value; byte/cache/atomicity checks only. |
| `source_descriptor_term_includes_empty_and_csdw_only_spans` | FRAME numeric gate. |

#### setup_sequence/mapped/core_tests/aggregate.rs

Source: [aggregate-tests][aggregate-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `real_text_and_two_paged_stores_share_one_token_and_retained_commit` | Total Δinput_count <512 for the real two-store retained commit. |

#### producer_delivery/tests.rs

Source: [delivery-tests][delivery-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `one_read_access_must_precede_one_projection_and_a_reduction_chooses_its_actual_outcome` | Read/project each exactly one aggregate visit. |
| `source_to_reduction_work_is_bounded_over_no_text_floods_independent_of_retained_text` | Each real source-to-observe no-text packet has 3<=Δinput_count<=512, independent of retained text. |

#### setup_sequence/mapped/phase/paged/revision/checksum/tests.rs

Source: [checksum-tests][checksum-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `checksum_actual_frozen_revision_domains_match_literal_fixtures_across_pair_seams` | CHECKSUM-QUERY. |
| `checksum_explicit_query_work_has_no_other_owner_or_receipt_archive_term` | CHECKSUM-QUERY. |

#### setup_sequence/mapped/phase/paged/revision/replay/tests.rs

Source: [replay-tests][replay-tests].

| Existing test | Counter gate / additional assertion |
| --- | --- |
| `paged_replay_preserves_literal_body_partitions_empty_pairs_and_reader_drop` | REPLAY-QUERY. |
| `paged_replay_keeps_selected_retired_owner_after_reuse_and_assessment_changes` | REPLAY-QUERY. |
| `paged_replay_work_is_selected_source_only_and_pins_radix_boundaries` | REPLAY-QUERY. |
| `paged_replay_structurally_ambiguous_owner_keeps_exact_bytes_and_assessment` | REPLAY-QUERY. |

### Supporting page/index primitive readers

These read local `PageWork.steps` directly, rather than TLS PAGES. They protect
the real primitive steps subsequently forwarded to PAGES by the adapters.

| Source / existing test | Bound |
| --- | --- |
| [paged_slots/tests.rs][slot-tests] `real_paged_insertions_are_bounded_across_multiple_radix_levels` | Each actual insertion delta <=32*LEVELS. |
| [batch/tests.rs][batch-tests] `generated_batches_match_ordered_oracle_at_every_residue_and_multi_root_wrap` | Each generated batch delta <=96*(n+LEVELS). |
| batch/tests.rs `tiny_generated_batches_have_no_old_item_term_and_preserve_retained_inventory` | Each single append delta <=96*(LEVELS+1), without an old-item term. |
| batch/tests.rs `staged_generated_lookup_matches_every_new_item_without_touching_old_pages` | Each staged generated lookup delta <=2*LEVELS+3. |
| [split/tests.rs][split-tests] `disjoint_target_and_rest_are_the_actual_items_across_every_boundary` | Split creation <=8*LEVELS+8; each disjoint get/get_mut <=3*LEVELS+5. |
| [active_index/tests.rs][index-tests] `actual_page_plans_moves_and_mutable_walks_are_bounded_across_four_radix_levels` | Each append <=256*L; each coordinate/owner lookup exactly slots.identity().2+2; mutable walk <=64*(count+1)*L. |
| active_index/tests.rs `reuse_and_batch_cleanup_work_do_not_grow_with_retired_owner_history` | Reuse <=256*L and batch cleanup <=64*2*L despite retired history. |
| active_index/tests.rs `errors_last_target_abort_and_unwind_clear_all_scratch_at_zero_headroom` | Abort/unwind <=64*(count+1)*L; Drop cleanup exactly count*(1+2*(slots.identity().2+2)). |

The [test-only nonretiring reference producer][reference] also collects
Work.inputs around dispatch/unknown/terminal. Its purpose is behavioral
comparison, not a larger work allowance for the real producer. Run it outside
the real route's TLS window. Likewise, a before/after oracle accessing stored
frames/owners may change PAGES and must not be included accidentally.

### Copied-source measurement consumer

[gate.rs][measure-gate] owns the separate harness-side thread-local `PHASE`
Cell, exposed by `phase(n)` and `phase_count()`. It is **outside Freeze C's
crate::work_counter taxonomy**: it lives in the temporary measurement allocator
crate, not the production library. It preserves the existing phase aux bound
rather than adding a library counter or a new work allowance. In the copied
source only, [run.py][measure-run] places
`phase(targets + roles + validations + captures + publications)`
after real Host dispatch/terminal wrapper calls;
Work.inputs is excluded because raw/page work is measured separately.
`phase()` accumulates only while the harness WORK flag is enabled; the
counter is cumulative TLS and `phase_count()` reads it without incrementing.
[probe.rs][probe] samples it for delivery deltas and the final PHASE report;
[host_probe.rs][host-probe] uses those deltas for the existing aux assertions
below. It is not a public runtime metric or an additional disjoint subtotal.

[probe.rs][probe] samples raw, page, catalog, freeze and assessment deltas;
[host_probe.rs][host-probe] `measurement_work` enforces RAW/PAGE/CAT with the
same existing extra active-source pass and `aux <=20*(a+r+3)`, plus an aux
positive lower bound for nonempty target sets. It requires FREEZE==26*f,
snapshot work==3*changed, changed<=a+r+u+1 and relevance<=12*(a+r+u+1).
`measurement_versions` separately derives changed owners from current facts
and requires writes==changed and snapshot work==3*changed. Independent oracle
scans remain outside the work window. See the
[accepted measurement contract](2026-12-12-copy-traversal-measurement-contract.md)
for route-specific fail/report-only classification, not a timing threshold.

[run.py][measure-run] rewrites only a temporary copied source: its toggle
returns early from the test-only counters for informational timed passes,
then enables them in the SAME executable for the paired work pass. This is
not the production cfg and is not a claim of production-binary latency.
It also captures the existing phase aux fields at real wrapper return sites.
No corresponding hook or dependency is added to the library. The on-demand
cadence and accepted historical baseline remain separate from the counter
freeze; neither a counter reference nor a green smoke run replaces them.

## How completeness of this reference was checked

The source baseline is still `04ee95ae`; main `6e2bf248` adds documentation
only. The completeness recheck for the coordinator's 2026-12-19 plan used
these read-only searches from the repository root:

```sh
rg -n 'work_counter::|use .*work_counter' crates/irig106-tmats/src --glob '*.rs'
rg -n '\bstep\s*\(' crates/irig106-tmats/src --glob '*.rs'
rg -n '\.(steps|targets|roles|validations|captures|publications|inputs)\b|FreezeAudit|assessment_counts|assessment_bytes' crates/irig106-tmats/src --glob '*.rs'
rg -n 'work_counter::|FreezeAudit|phase_count' scripts/measurement --glob '*.rs' --glob '*.py'
```

Matches were classified before mapping counter files. The broad field-name
search also matches [targeting.rs][targeting]'s actual output-list `targets`
and [admitted_counter_union.rs][counter-union]'s printed `assessment_bytes`
label; neither is work instrumentation. Every returned counter or harness
source file was matched to a source link in this reference. Increment
functions and imported reader aliases were then followed to their real call
sites, local helpers and named test callers; the assertions, not the mere
presence of a read, supplied the bounds in the tables. The work_counter Cell
and guard definitions were also compared against the stored-counter table.
The step search includes both `.step()` and bare `step()` wrappers: its
production files are paged_slots.rs, batch.rs, split.rs, active_index.rs,
retirement/locator.rs and retirement/queues.rs. All are documented above,
including the batch callers in framed.rs and their contribution to FRAME.
The batch call sites were grouped by enclosing function to check the listed
per-function inventory; its three reader bounds were read in batch/tests.rs.
No additional unlisted work_counter file or step site remained in this scope.
The adjacent query/slot-move counters named in Scope are outside this freeze.

This is a static reference-completeness check, not proof that every possible
uninstrumented loop is counted. Grep alone does not resolve aliases, establish
cfg behavior or prove an independent oracle; that requires the source review
and sensitivity checks described here. Repeat the search and follow new
imports/helpers when production code changes; do not treat these commands as
an automatic approval or a replacement for the existing regression gates.

## Maintaining a frozen counter correctly

Freeze means **maintain the existing evidence**, not stop instrumenting a real
loop when its implementation changes. No new counter kind, field or subtotal
taxonomy without a concrete regression and reviewed justification. An observed
regression may require adding an existing-counter increment at a newly visited
site; that is different from adding a new measurement dimension.

1. Identify the changed real traversal/copy/publication, its existing unit and
   enclosing window. Update increments alongside actual visits; never insert
   a formula computed from expected owner/history lengths in place of visits.
2. Keep source-admission, changed-only snapshot and catalog work separate.
   Do not move an old/history scan into the per-visited relevance check or
   the phase allowance. Keep post-commit publish under its lookup guard.
3. Preserve cfg(test) storage/updates, private visibility, thread-local delta
   discipline and no-allocation observation windows. Never retain a raw source
   or add a production Host field to measure it. Do not nest FreezeAudit.
4. If an algorithm genuinely changes a coefficient, derive it from the actual
   loops and review the affected gate and its independent dimensions. Do not
   raise a constant just to make the red test pass. Keep zero-change, reused
   coordinate, empty owner, long-history, late-refusal and unwind cases alive.
5. Run the affected named tests above plus the existing relevant sensitivity
   probes. Restore/bypass the changed increment or add the forbidden rescan
   and confirm the expected assertion fails. A missing-result crash is not
   positive evidence that a work bound is sensitive. Keep independent f/c/v
   oracles independent of stored descriptor/plan counts.
6. Update this source-site/reader reference in the same reviewed PR. If source
   hashes change, follow the deliberate
   [measurement inventory review](../../scripts/measurement/README.md#contributor-workflow-deliberate-inventory-review)
   too: new calls stay UNREVIEWED until explicitly attributed. No automatic
   hash/attribution approval, new test taxonomy or extra scale campaign.

Keep atomicity, qualification behavior, identity/stale-reference guards and
all existing regressions. Do not unwind the paged/version architecture as part
of this freeze. An operational sample or concrete defect may justify reopening
its scope, through the [recorded owner decisions](2026-12-13-cli-practicality-audit.md#owner-freeze-decisions-2026-12-14).
The separate checksum/replay query counters and allocator oracles keep their
own contracts; this reference does not replace those gates or authorize their
expansion.

[counter]: ../../crates/irig106-tmats/src/work_counter.rs
[lib]: ../../crates/irig106-tmats/src/lib.rs
[budget]: ../../crates/irig106-tmats/src/budget.rs
[setup-data]: ../../crates/irig106-tmats/src/setup_data.rs
[core-source]: ../../crates/irig106-tmats/src/core_source.rs
[source-observation]: ../../crates/irig106-tmats/src/source_observation.rs
[record-inputs]: ../../crates/irig106-tmats/src/record_inputs.rs
[layout]: ../../crates/irig106-tmats/src/setup_layout.rs
[owned]: ../../crates/irig106-tmats/src/owned_setup.rs
[provenance]: ../../crates/irig106-tmats/src/setup_provenance.rs
[core-evidence]: ../../crates/irig106-tmats/src/core_evidence.rs
[delivery]: ../../crates/irig106-tmats/src/producer_delivery.rs
[frame-kernel]: ../../crates/irig106-tmats/src/sequence_framing/kernel.rs
[mapped]: ../../crates/irig106-tmats/src/setup_sequence/mapped.rs
[inputs]: ../../crates/irig106-tmats/src/setup_sequence/mapped/inputs.rs
[payload]: ../../crates/irig106-tmats/src/setup_sequence/mapped/payload.rs
[kernel]: ../../crates/irig106-tmats/src/setup_sequence/mapped/kernel.rs
[phase]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase.rs
[recipient]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/recipient.rs
[dynamic]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/dynamic.rs
[strict]: ../../crates/irig106-tmats/src/setup_sequence/mapped/strict.rs
[slots]: ../../crates/irig106-tmats/src/paged_slots.rs
[split]: ../../crates/irig106-tmats/src/paged_slots/split.rs
[index]: ../../crates/irig106-tmats/src/active_index.rs
[paged]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged.rs
[locator]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/retirement/locator.rs
[queues]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/retirement/queues.rs
[freeze]: ../../crates/irig106-tmats/src/setup_sequence/mapped/strict/revision.rs
[framed]: ../../crates/irig106-tmats/src/setup_sequence/mapped/framed.rs
[assessment]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/assessment.rs
[revision]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/revision.rs
[views]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/host/views.rs
[readings]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/host/readings.rs
[phase-tests]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/tests.rs
[dynamic-tests]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/dynamic/tests.rs
[paged-tests]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/tests.rs
[retirement-tests]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/retirement/tests.rs
[locator-tests]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/retirement/locator/tests.rs
[host-tests]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/host/tests.rs
[freeze-tests]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/revision/tests.rs
[assessment-tests]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/assessment/tests.rs
[framed-tests]: ../../crates/irig106-tmats/src/setup_sequence/mapped/framed/tests.rs
[aggregate-tests]: ../../crates/irig106-tmats/src/setup_sequence/mapped/core_tests/aggregate.rs
[delivery-tests]: ../../crates/irig106-tmats/src/producer_delivery/tests.rs
[checksum-tests]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/revision/checksum/tests.rs
[replay-tests]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/revision/replay/tests.rs
[slot-tests]: ../../crates/irig106-tmats/src/paged_slots/tests.rs
[split-tests]: ../../crates/irig106-tmats/src/paged_slots/split/tests.rs
[index-tests]: ../../crates/irig106-tmats/src/active_index/tests.rs
[reference]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/reference.rs
[probe]: ../../scripts/measurement/probe.rs
[host-probe]: ../../scripts/measurement/host_probe.rs
[measure-run]: ../../scripts/measurement/run.py
[batch]: ../../crates/irig106-tmats/src/paged_slots/batch.rs
[batch-tests]: ../../crates/irig106-tmats/src/paged_slots/batch/tests.rs
[checksum-domain]: ../../crates/irig106-tmats/src/checksum_domain.rs
[replay]: ../../crates/irig106-tmats/src/replay.rs
[sequence]: ../../crates/irig106-tmats/src/setup_sequence.rs
[measure-gate]: ../../scripts/measurement/gate.rs
[targeting]: ../../crates/irig106-tmats/src/setup_sequence/mapped/phase/paged/targeting.rs
[counter-union]: ../../crates/irig106-tmats/src/admitted_counter_union.rs
