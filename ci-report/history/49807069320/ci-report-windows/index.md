# ci-report/ci-report-windows — failure

Step logs:
- [cargo-test.log](./cargo-test.log) (19168 bytes)
- [npm-ci.log](./npm-ci.log) (143 bytes)
- [vitest.log](./vitest.log) (54290 bytes)

### cargo-test — FAILED (exit 101)

```
test file_actions::tests::show_in_folder_falls_back_to_the_parent_folder ... ok
test filenames::tests::no_trailing_dot_or_space_and_emoji_survive ... ok
test filenames::tests::free_bytes_works_or_yields_none ... ok
test filenames::tests::platform_subfolders_use_display_names_and_other ... ok
test filenames::tests::folder_probe_passes_on_a_writable_dir ... ok
test filenames::tests::render_fills_every_token ... ok
test filenames::tests::render_of_unvalidated_template_leaves_unknown_tokens ... ok
test filenames::tests::reserved_device_names_are_suffixed ... ok
test filenames::tests::collision_gets_the_next_free_number ... ok
test filenames::tests::space_message_names_both_numbers ... ok
test filenames::tests::space_requirement_multiplies_by_the_conversion_factor ... ok
test filenames::tests::stem_is_capped_at_200_chars_on_a_char_boundary ... ok
test filenames::tests::unknown_token_errors_with_the_valid_list ... ok
test filenames::tests::validate_accepts_known_tokens_and_prose ... ok
test health::tests::find_on_path_scans_entries ... ok
test health::tests::executable_binary_passes ... ok
test health::tests::bundled_components_expect_siblings_next_to_engine ... ok
test health::tests::recognizes_ytdlp_version_output ... ok
test health::tests::path_components_flag_missing_names ... ok
test health::tests::report_is_ok_only_when_every_component_is ... ok
test health::tests::missing_binary_is_flagged ... ok
test filenames::tests::partial_siblings_lists_part_fragments_ytdl_temp ... ok
test history::tests::cached_thumbnail_refuses_hostile_ids ... ok
test history::tests::cached_thumbnail_loads_as_a_data_url ... ok
test history::tests::cached_thumbnail_unknown_id_is_an_error ... ok
test history::tests::cached_thumbnail_refuses_oversized_files ... ok
test history::tests::append_then_load_roundtrip_newest_first ... ok
test history::tests::check_files_answers_one_batched_result ... ok
test history::tests::failure_records_class_sentence_and_capped_output ... ok
test history::tests::deletion_rejects_missing_entries_files_and_bad_modes ... ok
test history::tests::clear_keeps_records_only_files_stay ... ok
test history::tests::legacy_00x_entries_load_with_defaults_and_inferred_platform ... ok
test history::tests::missing_or_corrupt_file_loads_empty ... ok
test history::tests::permanent_is_refused_without_the_confirmation_flag ... ok
test history::tests::platform_without_trash_returns_the_typed_error ... ok
test history::tests::load_fills_thumb_path_from_the_cache_dir ... ok
test history::tests::permanent_mode_needs_nothing_but_the_confirmation_flag ... ok
test history::tests::thumb_path_never_escapes_the_cache_dir ... ok
test metadata::tests::age_restricted_failure_classifies_as_auth_required ... ok
test metadata::tests::cancel_flips_the_registered_flag_and_ignores_unknown_ids ... ok
test metadata::tests::metadata_args_carry_cookies_proxy_and_impersonate ... ok
test metadata::tests::metadata_args_download_nothing_and_bound_the_playlist ... ok
test metadata::tests::not_a_video_failure_classifies_through_the_classifier ... ok
test metadata::tests::parses_audio_only_video ... ok
test metadata::tests::parses_live_stream_as_live ... ok
test history::tests::trash_mode_moves_file_then_removes_entry ... ok
test metadata::tests::parses_playlist_with_bounded_entries_and_total ... ok
test metadata::tests::parses_single_video_with_sorted_unique_heights ... ok
test metadata::tests::preview_other_failures_and_non_failures_never_retry ... ok
test metadata::tests::preview_retries_exactly_once_without_the_browser_flag ... ok
test metadata::tests::preview_without_a_browser_source_never_retries ... ok
test metadata::tests::stray_prefix_and_bad_json_are_handled ... ok
test metadata::tests::playlist_preview_is_hard_capped_at_100_entries ... ok
test history::tests::remove_keeps_records_only_files_stay ... ok
test migrate::tests::absent_legacy_dirs_do_nothing ... ok
test migrate::tests::existing_new_history_blocks_the_whole_import ... ok
test migrate::tests::existing_new_settings_and_engine_block_too ... ok
test migrate::tests::import_counts_history_entries ... ok
test migrate::tests::import_copies_settings_history_and_engine ... ok
test migrate::tests::import_tolerates_missing_pieces_and_leaves_legacy_untouched ... ok
test migrate::tests::legacy_dirs_without_the_expected_files_do_nothing ... ok
test migrate::tests::import_works_with_history_only ... ok
test platform::tests::every_first_class_platform_has_a_profile_row ... ok
test platform::tests::host_matching_strips_www_and_m_prefixes_only ... ok
test platform::tests::impersonate_stays_on_for_every_platform ... ok
test platform::tests::instagram_shapes ... ok
test platform::tests::look_alikes_and_plain_words_are_other_or_errors ... ok
test platform::tests::normalize_adds_the_https_scheme ... ok
test platform::tests::normalize_keeps_userinfo_and_port_out_of_the_host_check ... ok
test platform::tests::normalize_takes_the_first_link_from_surrounding_words ... ok
test platform::tests::normalize_trims_surrounding_whitespace ... ok
test platform::tests::rutube_shapes ... ok
test platform::tests::unsupported_message_names_the_platform_for_first_class_only ... ok
test platform::tests::vk_shapes ... ok
test platform::tests::youtube_shapes ... ok
test presets::tests::argv_audio_mp3_192 ... ok
test presets::tests::argv_audio_original ... ok
test presets::tests::argv_best_quality_2160 ... ok
test presets::tests::argv_custom_combination ... ok
test presets::tests::argv_universal_mp4_1080_with_toggles ... ok
test migrate::tests::preexisting_marker_blocks_even_a_fresh_legacy ... ok
test migrate::tests::marker_blocks_a_second_run ... ok
test presets::tests::best_available_omits_cap_and_sort ... ok
test presets::tests::capped_selectors_never_height_filter_the_audio_branch ... ok
test presets::tests::every_preset_id_parses_and_labels ... ok
test presets::tests::mkv_retry_on_container_refusal_only ... ok
test presets::tests::phases_are_classified_from_engine_lines ... ok
test presets::tests::resolution_is_a_cap_never_an_upscale ... ok
test presets::tests::single_file_fallback_branches_exist ... ok
test presets::tests::swap_merge_to_mkv_rewrites_only_the_mp4_pair ... ok
test presets::tests::unsupported_toggles_carry_reasons ... ok
test proxy::tests::accepted_forms ... ok
test proxy::tests::credentials_are_masked ... ok
test proxy::tests::empty_means_direct ... ok
test proxy::tests::platform_override_wins_then_global ... ok
test proxy::tests::rejected_forms_carry_a_reason ... ok
test queue::tests::a_job_flows_through_the_whole_machine ... ok
test queue::tests::a_missing_cookie_store_retries_once_without_the_browser_flag ... ok
test queue::tests::a_cookie_failure_retries_once_without_cookies ... ok
test queue::tests::a_playlist_becomes_one_batch ... ok
test queue::tests::a_missing_store_that_fails_cookieless_fails_as_auth_required ... ok
test queue::tests::a_space_shortfall_waits_and_force_continues ... ok
test queue::tests::a_stall_counts_as_transient ... ok
test queue::tests::an_unwritable_folder_holds_the_whole_queue ... ok
test queue::tests::cancelled_jobs_never_write_history ... ok
test queue::tests::cancel_deletes_partials_unless_the_setting_keeps_them ... ok
test queue::tests::commands_reject_illegal_transitions ... ok
test queue::tests::completed_and_failed_jobs_write_history ... ok
test queue::tests::dispatch_is_first_in_first_out ... ok
test queue::tests::history_records_the_size_of_the_file_on_disk ... ok
test queue::tests::legal_transition_table_matches_the_contract ... ok
test queue::tests::pause_keeps_the_partial_files ... ok
test queue::tests::paused_jobs_never_write_history ... ok
test history::tests::eviction_at_capacity_removes_oldest_and_its_thumbnail ... ok
test queue::tests::persistence_keeps_only_unfinished_jobs_and_round_trips ... ok
test queue::tests::postprocess_failed_gets_exactly_one_retry_regardless_of_the_setting ... ok
test queue::tests::progress_bytes_are_derived_from_the_engine_line ... ok
test queue::tests::quit_saves_running_jobs_as_paused_and_holds_waiting_ones ... ok
test queue::tests::recovery_maps_running_to_paused_and_waiting_to_held ... ok
test queue::tests::restart_deletes_the_partial_files_first ... ok
test queue::tests::resume_restarts_with_an_unknown_percentage ... ok
test queue::tests::the_concurrency_limit_holds_extra_jobs ... ok
test queue::tests::the_per_platform_limit_holds_with_a_reason ... ok
test queue::tests::retry_backoff_is_15_then_60_and_exhausts ... ok
test quit_guard::tests::guard_off_quits_no_matter_what ... ok
test quit_guard::tests::guard_on_with_nothing_unfinished_quits ... ok
test quit_guard::tests::guard_on_with_unfinished_jobs_asks ... ok
test quit_guard::tests::the_default_is_off ... ok
test quit_guard::tests::the_flag_round_trips ... ok
test queue::tests::the_same_link_can_be_added_twice ... ok
test settings::tests::auth_sources_persist_across_a_roundtrip ... ok
test settings::tests::cookie_mode_persists_and_absent_means_none ... ok
test settings::tests::corrupt_file_loads_defaults_silently ... ok
test settings::tests::invalid_auth_values_drop_with_a_notice ... ok
test settings::tests::invalid_proxy_overrides_drop_with_a_notice ... ok
test settings::tests::invalid_values_fall_back_to_their_default_with_one_notice ... ok
test settings::tests::legacy_file_carries_all_four_legacy_keys ... ok
test settings::tests::legacy_file_migrates_to_v2_with_defaults ... ok
test settings::tests::legacy_file_with_invalid_value_falls_back_and_notices ... ok
test settings::tests::engine_path_override_persists ... ok
test settings::tests::non_object_auth_container_drops_entirely ... ok
test settings::tests::missing_file_loads_defaults ... ok
test settings::tests::partial_v2_file_backfills_missing_fields ... ok
test settings::tests::s3_defaults_table ... ok
test settings::tests::proxy_overrides_persist_across_a_roundtrip ... ok
test settings::tests::save_is_atomic_and_leaves_no_temp_file ... ok
test settings::tests::schema_and_theme_only_file_loads_fully_defaulted_without_notice ... ok
test settings::tests::save_then_load_roundtrips ... ok
test settings::tests::theme_null_means_no_choice_yet_and_theme_values_validate ... ok
test settings::tests::unknown_schema_version_still_loads_preserving_keys ... ok
test settings::tests::v2_configured_auth_is_kept_as_is ... ok
test settings::tests::v2_file_loads_as_is ... ok
test settings::tests::v2_file_without_auth_honors_an_explicit_legacy_source ... ok
test settings::tests::v2_file_without_auth_key_gets_the_defaults_table ... ok
test settings::tests::v2_file_without_auth_key_is_cookie_free ... ok
test settings::tests::v2_untouched_default_auth_migrates_to_cookie_free ... ok
test settings::tests::unknown_keys_are_preserved_across_a_roundtrip ... ok
test start_helpers_tests::custom_preset_options_land_in_custom_format ... ok
test start_helpers_tests::explicit_preset_wins_and_unknown_ids_are_refused ... ok
test start_helpers_tests::legacy_mode_pulls_the_remembered_preset_into_its_family ... ok
test start_helpers_tests::folders_resolve_explicit_then_system_default_then_fallback ... FAILED
test start_helpers_tests::resolution_zero_means_best_available ... ok
test start_helpers_tests::path_env_prepends_the_engine_dir ... ok
test start_helpers_tests::upload_dates_split_into_year_and_iso_date ... ok
test thumbnail::proxy_tests::a_thumbnail_goes_direct_without_any_proxy_or_from_a_non_https_url ... ok
test thumbnail::proxy_tests::a_thumbnail_uses_the_platform_override_before_the_global_proxy ... ok
test thumbnail::proxy_tests::thumbnail_hosts_map_to_their_platform ... ok
test thumbnail::tests::allowlist_matches_first_class_platform_hosts ... ok
test thumbnail::tests::allowlist_rejects_lookalikes_and_other_hosts ... ok
test thumbnail::tests::base64_matches_the_standard_vectors ... ok
test thumbnail::tests::only_plain_https_urls_have_hosts ... ok
test updater::tests::linux_asset_url ... ok
test updater::tests::missing_asset_is_none ... ok
test updater::tests::nightly_api_url ... ok
test updater::tests::parses_linux_download_url ... ok
test updater::tests::parses_windows_download_url ... ok
test updater::tests::part_path_keeps_extension_and_appends_part ... ok
test updater::tests::unknown_os_has_no_asset ... ok
test updater::tests::windows_asset_url ... ok
test updater::tests::client_builds_direct_and_with_a_proxy ... ok
test queue::tests::pause_all_and_resume_all_sweep_the_queue ... ok
test queue::tests::automatic_retries_follow_the_error_class_table ... ok

failures:

---- start_helpers_tests::folders_resolve_explicit_then_system_default_then_fallback stdout ----

thread 'start_helpers_tests::folders_resolve_explicit_then_system_default_then_fallback' (9168) panicked at src\lib.rs:213:9:
assertion `left == right` failed: blank path uses the default
  left: "C:\\Users\\runneradmin\\Downloads"
 right: "/home/me/Videos"
note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace


failures:
    start_helpers_tests::folders_resolve_explicit_then_system_default_then_fallback

test result: FAILED. 262 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.64s

[1m[91merror[0m: test failed, to rerun pass `--lib`
```
