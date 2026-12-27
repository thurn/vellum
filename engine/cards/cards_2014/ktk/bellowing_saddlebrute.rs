// Generated from the card store by `just card header`: notes go below the end marker.
//! Bellowing Saddlebrute {3}{B}
//! Creature — Orc Warrior, 4/5
//!
//! Raid — When this creature enters, you lose 4 life unless you attacked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BellowingSaddlebrute
    .abilities(&[Ability::triggered(&Trigger::ENTERS).effect(&if_then(
        Condition::Not(&Condition::AttackedThisTurn(Players::You)),
        &lose_life(you(), 4),
    ))])
    .flavor_words(&[FlavorWord::new(0, "Raid")])
    .card();
