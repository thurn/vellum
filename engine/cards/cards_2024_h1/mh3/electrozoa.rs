// Generated from the card store by `just card header`: notes go below the end marker.
//! Electrozoa {2}{U}
//! Creature — Jellyfish, 3/1
//!
//! Flash
//! Flying
//! When this creature enters, you get {E}{E} (two energy counters).
//! At the beginning of your first main phase, tap this creature unless you pay {E}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Electrozoa
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(&unless(
            &Effect::Tap(this()),
            you(),
            Cost::part(&CostPart::PayCounters(CounterKind::Energy, 1)),
        )),
    ])
    .card();
