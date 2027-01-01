//! The facade other crates import: Vellum's rules (`vellum_rules`) and the game state they run
//! on (`vellum_kernel`), each under the path it had when the engine was one crate.
//! `docs/engine-architecture.md` is the design.
//!
//! The engine is a state machine that never calls the AI: [`next`] advances a [`State`] until
//! a player must decide or the game ends, and [`apply`] consumes one [`Choice`]. It is generic
//! over the state's storage [`Layout`]; in [`Small`], the one search runs on, the state is one
//! flat `Copy` value. The cards live in shared read-only tables ([`CardTable`],
//! [`GameTable`]). Players see the game only through an [`Observation`].
//!
//! The generic operations are also available for each concrete layout. A
//! concrete call here lets downstream crates share one compiled copy of the
//! rules for that layout when they build with generic sharing enabled.

// The game state and everything that writes it are the kernel's.
pub use vellum_kernel::DayNight;
pub use vellum_kernel::copiable::additions;
pub use vellum_kernel::format::{Format, ZoneRule};
pub use vellum_kernel::mana_memory::REMEMBERED_MANA;
pub use vellum_kernel::repeats::{SAME_STATE_LIMIT, SameState};
pub use vellum_kernel::subtypes::GameSubtypes;
pub use vellum_kernel::{
    bitboard, chance, chosen, decision, definition, edit, filter, fixed, ids, memos, observation,
    protection, query, reference, relayout, repeats, rng, sorting, stacks, state, static_ability,
    table, zone,
};
// The rules' modules, among them `layout` and `profile`: the kernel's layouts and restriction
// profiles, with the rules' stops beside the profiles. A card file with a Rust body takes the
// rules library, `CustomBody` and `custom_body` from `vellum_rules` itself.
pub use vellum_rules::casting::{allows_face, divides_among, sacrifice_x};
pub use vellum_rules::combat::only_attacks_alone;
pub use vellum_rules::continuous::combat_rules::blocker_bounds;
pub use vellum_rules::keywords::echo::came_under_control as echo_came_under_control;
pub use vellum_rules::mana::Units as ManaUnits;
pub use vellum_rules::replacement::entering_cost;
pub use vellum_rules::replacement::event;
pub use vellum_rules::replacement::protected as protected_from_source;
pub use vellum_rules::replacement::turns::next_turn_player;
pub use vellum_rules::{card, coverage, engine, layout, profile};

pub use bitboard::Bitboard;
pub use decision::{
    Answers, Candidates, Choice, Decision, DecisionKind, OPTIONS, Opt, Outcome, Refusal, Replay,
    StallReason, Step,
};
pub use ids::{CardId, CardIx, LargeCardIx, LargeSlot, Seat, Slot, SlotId, SlotPlace};
pub use layout::{Large, Layout, LifeNumber, Number, SignedNumber, Small, UnsignedNumber};
pub use observation::Observation;
pub use profile::{
    Breakpoint, Limits, NextStop, Payment, Profile, StepStops, Stops, can_declare_blockers,
    next_step_stop, next_stop,
};
pub use relayout::Relayout;
pub use state::{State, TurnStep, Zone, ZoneKey};
pub use table::{CardTable, Decklist, GameTable, TableError};
pub use vellum_kernel::invariants::{At, Violation};
pub use vellum_kernel::{CombatPosition, Placement, StepPosition, StepTarget, TurnPhase};
pub use vellum_kernel::{Misfit, PlayerSet};
pub use vellum_rules::actions::throw::mat as throw_mat;
pub use vellum_rules::buyback_price;
pub use vellum_rules::cant_be_attacked;
pub use vellum_rules::graveyard_top_cost_cards;
pub use vellum_rules::offered_costs;
pub use vellum_rules::paid_action_threatened_by_stack;
pub use vellum_rules::tapped_bars_block;
pub use vellum_rules::zones::attractions::visit as visit_attractions;
pub use vellum_rules::zones::put_onto_battlefield;
pub use vellum_rules::zones::tokens::can_stack;
pub use vellum_rules::{
    AdvanceUntil, Counts, CustomBody, Game, Resolution, Scratch, StationsBy, Together,
    activation_costs_nothing, activation_mana, apply, apply_decided, apply_each,
    assigned_combat_damage, attack_limit, attack_refusal, beheld_now, block_refusal,
    cant_gain_life, cast_payable, castable_from_exile, castable_from_graveyard, changed_cost_with,
    changed_land_mana, check_references, check_state_based_actions, choosing_emerge_sacrifice,
    choosing_materials, chosen_cost_being_paid, commander_life_cost, concede, converge_x,
    cost_alternative, cost_alternatives, cost_asked_elsewhere, cost_awaits_draw, cost_being_cast,
    cost_from_exile, cost_from_their_hand, cost_in_hand, costs_in_hand_change, crew_power,
    custom_body, decision as compute_decision, defender_stops, exact_total_being_paid,
    exiles_what_is_beheld, flashback_paid, forage_objects, giving_up_any_number, granted_flashback,
    graveyard_life_cost, interchangeable, keeps_unspent_mana, land_plays_left, lethal_total,
    life_cost_for_amount, life_cost_for_mana, loyalty_added, mana_before_parts, mana_contribution,
    may_tap_more, miracle_payable, next, next_in_step, next_within, objects_being_chosen, observe,
    observe_with_resolving, offers_life_for_mana, only_aftermath_from_graveyard, paused_events,
    payable_responses, permission_met, phyrexian_least_life, playable_from_their_hand, pointless,
    position_key, preferred_damage, protected_from_everything, protected_from_opponents, rederive,
    refusal, saga_chapters, shadow_lets_block, share_creature_type, stations_by_now,
    stays_tapped_in_untap, takes_last_life, target_takes, target_tone, targets_together, view,
    ward_never_triggers, waterbends, wins_instead_of_drawing, x_unannounced,
};
pub use vellum_rules::{CombatBans, combat_bans_from_effects};

/// Read-only queries for an omniscient snapshot.
pub mod inspect {
    pub use vellum_rules::casting::{Action, Failure, why};
    pub use vellum_rules::combat::combat_damage_shares;
    pub use vellum_rules::continuous::layers::inspect::{
        AppliedLayer, Change, Characteristic, LayerReport, Source, object_layers,
    };
}

/// The engine's decision operations for the [`Large`] layout, compiled in a crate of their own.
pub use vellum_engine_large as large;

/// The engine's decision operations for the [`Small`] layout.
pub mod small {
    use super::{Answers, Choice, GameTable, Scratch, Small, State, Step};

    /// Advance the game to the next decision or result, as [`crate::next`] does.
    pub fn next(
        state: &mut State<Small>,
        table: &GameTable,
        scratch: &mut Scratch<Small>,
        answers: &mut dyn Answers<Small>,
    ) -> Step<Small> {
        super::next(state, table, scratch, answers)
    }

    /// Apply the player's choice, as [`crate::apply`] does.
    pub fn apply(
        state: &mut State<Small>,
        table: &GameTable,
        scratch: &mut Scratch<Small>,
        answers: &mut dyn Answers<Small>,
        choice: Choice,
    ) {
        super::apply(state, table, scratch, answers, choice);
    }

    /// The key of a position, as [`crate::position_key`] gives it.
    pub fn position_key(state: &State<Small>, table: &GameTable) -> u64 {
        super::position_key(state, table)
    }
}
