//! Every integration test of the session in one test binary. Each file under `tests/` is a
//! module here rather than a binary of its own: each binary links the whole engine and every
//! card (about 55 MB), so 39 of them made each rules change relink 39 binaries, and on macOS
//! each newly linked binary waits for the system's malware scan on its first launch.

mod cleanup_sacrifice;
mod common;

/// The folder of the frozen saves, opened through the helper so that the saves are inputs of
/// the tests that replay them.
pub(crate) fn saves_dir() -> std::path::PathBuf {
    let relative = "engine/crates/vellum_session_tests/tests/saves";
    vellum_test_files::read_dir(relative).expect("the saves folder");
    vellum_test_files::root()
        .expect("a checkout")
        .join(relative)
}
#[path = "common/play.rs"]
mod play;

mod ability_choices;
mod ability_events;
mod aftermath;
mod answers;
mod ante;
mod asks;
mod assist;
mod attack_limit;
mod auto_pay;
mod auto_settings;
mod backup;
mod behold;
mod blight;
mod cancel;
mod candidates;
mod card_records;
mod card_shapes;
mod casting_and_combat;
mod champion;
mod chance;
mod checkpoints;
mod chosen_prompts;
mod chosen_values;
mod class_levels;
mod clicks;
mod closing;
mod commander_start;
mod controlled;
mod copy_order;
mod copy_saves;
mod corpus;
mod cost_replay;
mod counters;
mod counters_among;
mod counters_or_tokens;
mod craft_materials;
mod damage_shields;
mod decayed_plate;
mod decider_saves;
mod declarations;
mod delegate;
mod departed_source;
mod disguise;
mod divisions;
mod edits;
mod effort_replay;
mod entering_forms;
mod escape_mark;
mod evidence;
mod exact_total;
mod exchanged_text;
mod exile_at_least;
mod exile_or_mana;
mod exiled_pair;
mod exploit;
mod extra_turn_button;
mod face_down;
mod fair;
mod fair_mulligans;
mod foraging;
mod free_casts;
mod full_control;
mod fuzz;
mod game_over;
mod game_structure;
mod games_ledger;
mod gifts;
mod given_conspire;
mod given_sticker_kicker;
mod graveyard_tabs;
mod hidden_picks;
mod human_seat_settings;
mod human_seats;
mod keyword_lines;
mod land_faces;
mod large_protocol;
mod left_and_right_piles;
mod library_reveals;
mod life_for_mana;
mod mana_prompts;
mod modes;
mod multiplayer;
mod myriad;
mod named_modes;
mod object_states;
mod omens;
mod opening_hand;
mod outside_casts;
mod own_turn;
mod paid_costs;
mod party;
mod pawprints;
mod payments;
mod phyrexian_cost;
mod picks;
mod piles;
mod pointless_targets;
mod prepare_marks;
mod preview;
mod printings;
mod private_looks;
mod processing;
mod promotion;
mod protocol_facts;
mod rebound;
mod refused;
mod replacement_saves;
mod resume_folder;
mod revealed_hands;
mod rewind;
mod rooms;
mod sacrifice_at_least;
mod saves;
mod script_build;
mod searched_outside;
mod sectors;
mod shortcuts;
mod source_words;
mod spree_and_special_actions;
mod supplements;
mod tap_any_number;
mod waterbend_costs;
mod write_failures;

mod ending_effects;
mod no_combat_damage;
mod script_order;
mod script_piles;
mod script_spans;
mod script_timing;
mod seen_cards;
mod sessions;
mod shared_deck;
mod smart_stops;
mod split_second;
mod splits;
mod stalls;
mod start_decks;
mod start_modes;
mod stickers;
mod stop_places;
mod stopped_games;
mod stopping;
mod streaming;
mod target_aim;
mod team_saves;
mod teamwork;
mod throws;
mod unannounced_x;
mod undergrowth;
mod undo;
mod zone_picks;

/// With `autotests = false`, every test file needs a module here or its own
/// Cargo test target, like the separate nightly fuzz harness.
#[test]
fn every_test_file_is_a_module_here() {
    let declared = include_str!("main.rs");
    let manifest = include_str!("../Cargo.toml");
    let mut missing = Vec::new();
    for entry in vellum_test_files::read_dir("engine/crates/vellum_session_tests/tests")
        .expect("the tests directory")
    {
        let path = entry.expect("a directory entry").path();
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let target = format!(r#"path = "tests/{stem}.rs""#);
        if path.extension().is_some_and(|e| e == "rs")
            && !declared.contains(&format!("\nmod {stem};"))
            && !manifest.lines().any(|line| line.trim() == target)
        {
            missing.push(stem.to_owned());
        }
    }
    assert!(
        missing.is_empty(),
        "add `mod <name>;` to tests/main.rs for {missing:?}"
    );
}
