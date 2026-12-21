// Generated from the card store by `just card header`: notes go below the end marker.
//! Drogskol Reaver {5}{W}{U}
//! Creature — Spirit, 3/5
//!
//! Flying
//! Double strike (This creature deals both first-strike and regular combat damage.)
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Whenever you gain life, draw a card.
// End of the generated card header.
// Phase draft 4465a15f6ce2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DrogskolReaver
    .keywords(
        Keywords::DOUBLE_STRIKE
            .union(Keywords::FLYING)
            .union(Keywords::LIFELINK),
    )
    .abilities(&[Ability::triggered(&Trigger::YOU_GAIN_LIFE).effect(&draw(you(), 1))])
    .card();
