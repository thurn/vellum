// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Boarders {2}{R}
//! Creature — Goblin Pirate, 3/2
//!
//! Raid — This creature enters with a +1/+1 counter on it if you attacked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinBoarders
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Fixed(1),
    ))
    .only_if(&Condition::AttackedThisTurn(you()))])
    .flavor_words(&[FlavorWord::new(0, "Raid")])
    .card();

