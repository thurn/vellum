//! Scenarios: black-box tests of the rules, one card at a time (architecture §17.1).
//!
//! A [`Scenario`] is a value: a [`Setup`] (where each card is, life, the turn and step), then
//! [`Action`]s, each a scripted decision or an [`Assertion`]. The value types are
//! `vellum_scenario_types`', re-exported here: a card file declares its scenarios against that
//! crate, which depends on the vocabulary alone, so only this crate, the runner, rebuilds with
//! the rules. [`run`] plays one through the engine's public decision API under the exact
//! profile, and is strict: every decision the engine offers must be scripted, so the decision
//! surface itself stays under test. [`to_json`] serializes scenarios for the oracle exporters
//! (§17.2), each with its [`trace`].

#[cfg(not(test))]
mod assertion_source;
#[cfg(not(test))]
mod json;
#[cfg(not(test))]
mod report;
#[cfg(not(test))]
mod run;
#[cfg(not(test))]
mod script;
#[cfg(not(test))]
mod setup;
#[cfg(not(test))]
mod shrink;

// Keep each test at its original path so existing check names and failure
// histories still identify the same behavior.
#[cfg(test)]
mod json {
    mod tests;
}
#[cfg(test)]
mod run {
    mod layouts {
        mod tests;
    }
    mod snapshot {
        mod tests;
    }
}
#[cfg(test)]
mod tests;

#[cfg(not(test))]
pub use json::{DumpOptions, Json, dump_entry, entry_json, to_json};
#[cfg(not(test))]
pub use report::{
    AutomaticTake, CoinFlip, Combatant, CountersPut, DamageChoice, DamageSplit, DieRoll, DoorOffer,
    Failure, Forced, GivesUp, ManaMade, ManaTapPayment, Offer, Position, SetupSource, StackItem,
};
#[cfg(not(test))]
pub use run::{
    Batching, CheckedPositions, DecisionVisitor, Difference, LayoutComparison, Live, Pair, Paired,
    TRACED, answer, check_references, checking_positions_once, describe, mana_activation, outcome,
    outcome_if_deterministic, outcome_with, paired_game, paired_games, plays_alike_in_both_layouts,
    plays_alike_with_batches, run, trace, trace_with, visit, visit_in, visit_with_layout, watch,
    watch_tagged, watch_with, without_engine_checks,
};
#[cfg(not(test))]
pub use script::{script, setup_source, source};
#[cfg(not(test))]
pub use setup::{Slots, position, position_in, with_layout};
#[cfg(not(test))]
pub use shrink::write_edits;
pub use vellum_scenario_types::{
    Action, Assertion, Counters, Ending, GameFormat, P0, P1, P2, P3, P4, P5, Permanent, Pick,
    PlayerSetup, Scenario, Setup, SharedSetup, TeamHands, TeamRules, prelude, team_wins,
};
