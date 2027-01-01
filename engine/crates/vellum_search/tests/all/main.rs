//! The agents' tests, in one binary: they play real cards through the crate's public API.
//! Only `allocations` has a binary of its own, because it installs a global allocator.

#![allow(clippy::large_stack_arrays)]

mod common;

mod agents;
mod any_counters;
mod batch;
mod bounce;
mod calibrate;
mod card_names;
mod card_shapes;
mod casting_and_combat;
mod chance;
mod chosen_combat;
mod commander;
mod costs_everything;
mod crowded;
mod damage_player_order;
mod deadguy_ale;
mod deadline;
mod decking;
mod dimir_hogaak;
mod doomsday;
mod draw_replacements;
mod either_payment;
mod eldrazi_aggro;
mod entry_choices;
mod entry_exile;
mod entry_life;
mod estimate;
mod expert;
mod families;
mod forgetful_fish;
#[cfg(feature = "frozen-opponent")]
mod frozen;
mod game_structure;
mod games;
mod greedy;
mod hidden_picks;
mod hold;
mod huge_numbers;
mod identical_triggers;
mod jeskai_control;
mod keep_tapped;
mod kiki_jiki;
mod land_sacrifice;
mod legacy_lands;
mod library_top;
mod life_for_amount;
mod long;
mod lucca_pairings;
mod main_two;
mod may_attach;
mod mcts;
mod mill_costs;
mod miniature;
mod multiplayer;
mod offered_land;
mod omni_aluren;
mod omni_aluren_positions;
mod outgrow;
mod overlay;
mod pairs;
mod pawprints;
mod payment_references;
mod piles;
mod prove;
mod prove_positions;
mod random_discard;
mod random_pick_replay;
mod relations;
mod rollout;
mod rollout_supplements;
mod sacrifice;
mod search_zones;
mod secret_numbers;
mod shared;
mod shrink;
mod splinter_twin;
mod stacked_counts;
mod supplements;
mod teams;
mod throws;
mod turn;
mod untap_self;
mod waste;
mod x_cycling;

/// The other seat of a table of two. A test at a table of two names it this way; rules code
/// asks the state for `opponents_of` or `next_player`.
trait Other {
    fn other(self) -> vellum_engine::Seat;
}

impl Other for vellum_engine::Seat {
    fn other(self) -> vellum_engine::Seat {
        match self {
            vellum_engine::Seat::P0 => vellum_engine::Seat::P1,
            vellum_engine::Seat::P1 => vellum_engine::Seat::P0,
            vellum_engine::Seat::P2
            | vellum_engine::Seat::P3
            | vellum_engine::Seat::P4
            | vellum_engine::Seat::P5 => panic!("two-player only"),
        }
    }
}
