// Generated from the card store by `just card header`: notes go below the end marker.
//! Nimble Mongoose {G}
//! Creature — Mongoose, 1/1
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! Threshold — This creature gets +2/+2 as long as there are seven or more cards in your graveyard.
// End of the generated card header.
// Provisional (unread d34603ca23c0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NimbleMongoose
    .keywords(Keywords::SHROUD)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
