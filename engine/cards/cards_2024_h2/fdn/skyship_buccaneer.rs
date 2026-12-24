// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyship Buccaneer {3}{U}{U}
//! Creature — Human Pirate, 4/3
//!
//! Flying
//! Raid — When this creature enters, if you attacked this turn, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshipBuccaneer
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::AttackedThisTurn(you()))
        .effect(&draw(you(), 1))])
    .flavor_words(&[FlavorWord::new(0, "Raid")])
    .card();

