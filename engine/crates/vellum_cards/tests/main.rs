//! Every integration test of the card library in one test binary. Each file under `tests/` is a
//! module here rather than a binary of its own: each binary links the whole engine and every
//! card, so 7 of them made a one-line `vellum_rules` change relink 7 binaries.

// Counts say which tokens of a stack they count (engine/clippy.toml).
#![deny(clippy::disallowed_methods)]

mod agree;
mod alike_others;
mod attached_sacrifice;
mod attractions;
mod borrowed_links;
mod cast_offers;
mod chosen_damage;
mod commander_decks;
mod commander_returned;
mod copied_cards;
mod copy_target_tokens;
mod damage_watch;
mod departed_chooser;
mod departed_modified;
mod dump;
mod entering_visibility;
mod exhaust;
mod exile_counters;
mod exiled_with;
mod fixtures {
    pub mod formats;
}
mod graveyard_targets;
mod host_step_triggers;
mod illegal_player;
mod inspection;
mod keyword_costs;
mod land_types;
mod leveled_tokens;
mod loss_replacement;
mod milled_cards;
mod million_tokens;
mod moved_counters;
mod one_combat;
mod one_of_several_events;
mod others_in_stack;
mod outlet_while_resolving;
mod paid_targets;
mod powers_of_two;
mod prompts;
mod real_decks;
mod reflected_damage;
mod remembered_history;
mod replay;
mod restricted_mana;
mod restricted_x;
mod rollout_decks;
mod sacrifice_costs;
mod shared_ownerless;
mod shared_zones;
mod source_that_stays;
mod sourceless;
mod stacked_counts;
mod stacked_payers;
mod stacked_recipients;
mod stacked_sagas;
mod stacked_triggers;
mod starting_life;
mod taps_beside_mana;
mod target_order;
mod team_opponents;
mod team_results;
mod traded_owners;
mod uncounterable_source;
mod vecna;
mod villainous_order;
mod widened_decisions;
mod windows;
