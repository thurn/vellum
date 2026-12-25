// Generated from the card store by `just card header`: notes go below the end marker.
//! Emrakul's Messenger {1}{U}
//! Creature — Eldrazi Faerie Rogue, 2/1
//!
//! Devoid (This card has no color.)
//! Flying
//! Whenever you draw your second card each turn, create a 0/1 colorless Eldrazi Spawn creature
//! token with "Sacrifice this token: Add {C}."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SPAWN;

pub static CARD: CardDef =
    Printed::EmrakulsMessenger
        .keywords(Keywords::DEVOID.union(Keywords::FLYING))
        .abilities(&[
            Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
                .effect(&create_tokens(you(), &ELDRAZI_SPAWN, 1)),
        ])
        .card()
        .creating(&[&ELDRAZI_SPAWN]);
