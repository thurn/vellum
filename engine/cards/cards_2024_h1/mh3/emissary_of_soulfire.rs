// Generated from the card store by `just card header`: notes go below the end marker.
//! Emissary of Soulfire {1}{W}{U}
//! Creature — Djinn Monk, 1/4
//!
//! When this creature enters, you get {E}{E}{E} (three energy counters).
//! Pay {E}{E}: Put an exalted counter on target creature you control. Activate only as a sorcery.
//! (Whenever a creature you control attacks alone, it gets +1/+1 until end of turn for each
//! instance of exalted among permanents you control.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmissaryOfSoulfire
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 3)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            2,
        )]))
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&add_counters(target(), CounterKind::Exalted, 1))
        .as_a_sorcery(),
    ])
    // What each exalted counter gives the creature it is on.
    .grants(&[Ability::exalted()])
    .card();
