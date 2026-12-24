// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Fleet Spy {2}{U}
//! Creature — Human Pirate, 2/2
//!
//! Raid — When this creature enters, if you attacked this turn, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormFleetSpy
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::AttackedThisTurn(you()))
        .effect(&draw(you(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Raid")])
    .card();

