// Generated from the card store by `just card header`: notes go below the end marker.
//! Eager Trufflesnout {2}{G}
//! Creature — Boar, 4/2
//!
//! Trample (This creature can deal excess combat damage to the player or planeswalker it's
//! attacking.)
//! Whenever this creature deals combat damage to a player, create a Food token. (It's an artifact
//! with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// End of the generated card header.
// Provisional (unread ef7232850296, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::FOOD;

pub static CARD: CardDef = Printed::EagerTrufflesnout
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&create_tokens(
            you(),
            &FOOD,
            1,
        )),
    ])
    .card()
    .creating(&[&FOOD]);
