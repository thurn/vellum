//! Unit tests for `vellum_inspect` internals, run from `vellum_inspect_tests` so `vellum_inspect`
//! does not compile a second `lib` test harness at `opt-level = 2`.

#[test]
fn the_same_tree_is_at_no_distance() {
    vellum_inspect::internal_tests::moment_tests::the_same_tree_is_at_no_distance();
}

#[test]
fn a_moved_card_is_as_far_as_it_moved_and_a_lost_one_counts_whole() {
    vellum_inspect::internal_tests::moment_tests::a_moved_card_is_as_far_as_it_moved_and_a_lost_one_counts_whole();
}

#[test]
fn two_runs_never_share_a_file() {
    vellum_inspect::internal_tests::timeline_tests::two_runs_never_share_a_file();
}

#[test]
fn bare_prefix_matches_card_directory_without_sibling_prefix_collision() {
    vellum_inspect::internal_tests::corpus_tests::bare_prefix_matches_card_directory_without_sibling_prefix_collision();
}

#[test]
fn a_card_that_looks_like_another_keeps_one_name() {
    vellum_inspect::internal_tests::corpus_tests::a_card_that_looks_like_another_keeps_one_name();
}

#[test]
fn a_recording_named_only_by_a_convention_is_in_the_full_pack() {
    vellum_inspect::internal_tests::full_pack_tests::a_recording_named_only_by_a_convention_is_in_the_full_pack();
}

#[test]
fn scoped_merge_replaces_only_requested_prefixes() {
    vellum_inspect::internal_tests::corpus_tests::scoped_merge_replaces_only_requested_prefixes();
}

#[test]
fn stale_generated_names_are_replaced_by_the_cards_generated_recordings() {
    vellum_inspect::internal_tests::corpus_tests::stale_generated_names_are_replaced_by_the_cards_generated_recordings();
}

#[test]
fn shape_digest_separates_seat_boundaries_and_matches_sha256_vectors() {
    vellum_inspect::internal_tests::corpus_tests::shape_digest_separates_seat_boundaries_and_matches_sha256_vectors();
}

#[test]
fn a_manifest_names_its_library_path_dependencies_but_not_its_dev_dependencies() {
    vellum_inspect::internal_tests::sources_tests::a_manifest_names_its_library_path_dependencies_but_not_its_dev_dependencies();
}

#[test]
fn the_grant_comes_from_ignites_file_first() {
    vellum_inspect::internal_tests::runner_tests::the_grant_comes_from_ignites_file_first();
}

#[test]
fn a_growing_grant_starts_more_threads_while_jobs_remain() {
    vellum_inspect::internal_tests::runner_tests::a_growing_grant_starts_more_threads_while_jobs_remain();
}

#[test]
fn no_test_starts_after_the_stop() {
    vellum_inspect::internal_tests::runner_tests::no_test_starts_after_the_stop();
}

#[test]
fn parsed_cache_evicts_least_recently_used_entry() {
    vellum_inspect::internal_tests::recordings_tests::parsed_cache_evicts_least_recently_used_entry(
    );
}

#[test]
fn a_program_reads_its_own_names_and_suspects_from_anothers() {
    vellum_inspect::internal_tests::moment_names_tests::a_program_reads_its_own_names_and_suspects_from_anothers();
}

#[test]
fn only_a_certainly_missing_name_counts() {
    vellum_inspect::internal_tests::moment_names_tests::only_a_certainly_missing_name_counts();
}
