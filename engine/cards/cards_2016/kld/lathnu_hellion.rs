// Generated from the card store by `just card header`: notes go below the end marker.
//! Lathnu Hellion {2}{R}
//! Creature — Hellion, 4/4
//!
//! Haste
//! When this creature enters, you get {E}{E} (two energy counters).
//! At the beginning of your end step, sacrifice this creature unless you pay {E}{E}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LathnuHellion
    .keywords(Keywords::HASTE)
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 2)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::part(&CostPart::PayCounters(CounterKind::Energy, 2)),
        )),
    ])
    .card();
