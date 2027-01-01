---
id: 80995d33-3a5f-4c7a-91f2-77a614e7bc93
type: semantic
created: '2027-01-01T00:00:00Z'
namespace: specs/rules-management
title: "Evidence: rules management"
description: "The tests that show each requirement."
tags:
  - specs
  - testing
relationships:
  - type: relates-to
    target: /docs/specs/rules-management/requirements.md
---

# Evidence: rules management

Each row names a [requirement](requirements.md) and the tests that show it. `just evidence` runs every test, prints the result for each requirement,
and fails if a requirement has no row, a named test does not exist, or a test fails.

| Requirement | Tests |
|---|---|
| 1.1 | `layers::the_examples_are_valid`, `layers::an_organization_a_user_and_a_project_give_the_expected_text` |
| 1.2 | `layers::each_broken_document_is_refused_with_its_layer_and_file`, `layers::each_broken_waiver_and_scale_is_refused` |
| 1.3 | `layers::each_broken_document_is_refused_with_its_layer_and_file`, `server::an_entry_that_is_not_valid_is_refused_before_the_question` |
| 1.4 | `layers::each_broken_document_is_refused_with_its_layer_and_file`, `commands::check_prints_every_fault_and_ends_with_1` |
| 1.5 | `layers::two_active_entries_with_one_id_are_refused_and_both_files_are_named` |
| 1.6 | `layers::an_entry_that_is_not_active_is_not_used` |
| 2.1 | `layers::an_organization_a_user_and_a_project_give_the_expected_text`, `assembly::tests::without_a_held_lock_the_nearest_entry_wins_unless_it_is_excluded` |
| 2.2 | `organization::a_locked_rule_of_an_artifact_holds_whatever_the_project_says`, `organization::an_artifact_of_a_registry_is_fetched_once_and_then_needs_no_network`, `organization::an_artifact_that_is_not_what_the_digest_names_is_refused` |
| 2.3 | `organization::a_project_file_cannot_name_an_artifact` |
| 2.4 | `assembly::tests::without_a_held_lock_the_nearest_entry_wins_unless_it_is_excluded` |
| 2.5 | `assembly::tests::without_a_held_lock_the_nearest_entry_wins_unless_it_is_excluded` |
| 2.6 | `commands::a_branch_that_lowers_its_tier_keeps_the_rules_of_the_trunk`, `commands::a_worktree_follows_the_trunk_without_a_merge` |
| 2.7 | `commands::a_tag_cannot_take_the_place_of_the_trunk`, `config::tests::a_project_file_cannot_set_what_belongs_to_the_user` |
| 2.8 | `commands::without_a_trunk_the_working_folder_decides_and_the_text_says_why`, `commands::a_trunk_without_a_project_file_lets_a_new_project_be_set_up` |
| 2.9 | `commands::every_change_of_a_branch_is_pending`, `commands::a_changed_risk_scale_is_pending` |
| 2.10 | `commands::a_partial_clone_is_not_filled_from_the_network`, `commands::a_branch_that_lowers_its_tier_keeps_the_rules_of_the_trunk` |
| 2.11 | `config::tests::both_switches_are_off_until_somebody_turns_them_on`, `config::tests::the_command_line_wins_over_the_users_file` |
| 2.12 | `config::tests::the_command_line_wins_over_the_users_file`, `config::tests::a_project_file_cannot_set_what_belongs_to_the_user` |
| 2.13 | `commands::with_the_switches_off_git_never_runs` |
| 2.14 | `commands::with_the_switches_off_git_never_runs` |
| 3.1 | `assembly::tests::a_held_lock_always_wins`, `organization::a_locked_rule_of_an_artifact_holds_whatever_the_project_says` |
| 3.2 | `assembly::tests::a_held_lock_always_wins` |
| 3.3 | `assembly::tests::whatever_a_lock_defeats_is_said` |
| 3.4 | `layers::an_organization_a_user_and_a_project_give_the_expected_text`, `assembly::tests::a_waiver_counts_only_from_its_first_day`, `assembly::tests::a_waiver_for_another_project_does_nothing` |
| 3.5 | `assembly::tests::a_waiver_from_another_layer_is_ignored_and_reported` |
| 3.6 | `assembly::tests::a_waiver_in_use_is_shown_with_its_reason_owner_and_last_day` |
| 4.1 | `setup::tests::a_new_file_holds_every_kind_of_answer`, `config::tests::a_value_that_could_never_match_is_a_fault` |
| 4.2 | `categories::tests::every_category_has_to_match` |
| 4.3 | `categories::tests::one_shared_value_is_a_match` |
| 4.4 | `categories::tests::an_entry_without_categories_fits_every_project` |
| 4.5 | `categories::tests::a_category_that_is_not_set_leaves_the_entry_undecided`, `categories::tests::a_category_that_rules_out_wins_over_one_that_is_not_set` |
| 4.6 | `categories::tests::an_empty_list_is_set_and_matches_nothing` |
| 4.7 | `languages::tests::names_are_those_of_linguist`, `layers::a_tier_that_is_not_in_the_scale_is_refused` |
| 4.8 | `layers::layers_with_different_scales_are_refused_and_both_are_named` |
| 5.1 | `server::the_resource_is_listed_and_follows_the_files` |
| 5.2 | `server::the_resource_is_listed_and_follows_the_files` |
| 5.3 | `commands::show_prints_the_users_and_the_projects_rules` |
| 5.4 | `commands::show_prints_the_users_and_the_projects_rules`, `layers::a_body_keeps_its_form_below_its_statement_and_starts_no_line_at_the_margin` |
| 5.5 | `layers::an_organization_a_user_and_a_project_give_the_expected_text` |
| 5.6 | `text::tests::a_text_is_split_only_when_it_is_longer_than_the_limit`, `text::tests::a_long_text_comes_in_parts_that_leave_nothing_out`, `commands::a_long_text_is_printed_in_parts` |
| 5.7 | `commands::a_thousand_documents_take_less_than_a_second` |
| 6.1 | `server::setup_asks_for_what_is_missing_and_the_rule_is_then_in_force` |
| 6.2 | `server::setup_asks_for_what_is_missing_and_the_rule_is_then_in_force` |
| 6.3 | `server::setup_asks_for_what_is_missing_and_the_rule_is_then_in_force`, `setup::tests::comments_and_other_keys_stay` |
| 6.4 | `server::setup_asks_for_what_is_missing_and_the_rule_is_then_in_force` |
| 6.5 | `server::an_entry_is_written_only_after_a_yes` |
| 6.6 | `server::a_rule_of_an_organization_is_served_and_no_tool_can_change_it`, `organization::no_command_changes_the_artifact` |
| 6.7 | `server::without_the_switch_for_writes_no_tool_that_writes_is_listed` |
| 6.8 | `server::every_entry_is_found_with_the_reason_why_it_is_used_or_not` |
| 6.9 | `server::a_change_to_a_project_with_a_trunk_waits_for_its_merge` |
| 7.1 | `commands::hook_states_a_fact_and_reads_no_file` |
| 7.2 | `commands::hook_states_a_fact_and_reads_no_file` |
| 7.3 | `commands::hook_states_a_fact_and_reads_no_file` |
| 8.1 | `commands::check_prints_every_fault_and_ends_with_1` |
| 8.2 | `server::the_command_show_prints_what_the_server_serves` |
| 8.3 | `commands::a_branch_that_lowers_its_tier_keeps_the_rules_of_the_trunk` |
| 9.1 | `commands::the_trailer_points_to_the_project_rules_of_the_commit` |
| 9.2 | `commands::the_trailer_points_to_the_project_rules_of_the_commit` |
| 9.3 | `commands::without_the_switch_no_message_changes` |
| 9.4 | `commands::a_trailer_that_cannot_be_made_does_not_stop_the_commit` |
| 9.5 | `commands::a_message_gets_one_trailer_and_keeps_the_rest` |
| 9.6 | `trailer::tests::each_organization_layer_is_named_with_its_digest`, `organization::the_trailer_and_its_log_name_the_artifact` |
| 9.7 | `commands::a_personal_rule_leaves_only_a_mark` |
| 9.8 | `commands::the_audit_log_says_which_rules_are_behind_a_trailer` |
| 9.9 | `commands::the_audit_log_says_which_rules_are_behind_a_trailer`, `commands::without_the_audit_log_there_is_no_trailer` |
| 9.10 | `commands::the_audit_log_says_which_rules_are_behind_a_trailer` |
| 9.11 | `commands::the_audit_log_says_which_rules_are_behind_a_trailer` |
