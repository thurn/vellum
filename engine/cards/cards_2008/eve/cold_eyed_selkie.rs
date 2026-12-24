// Generated from the card store by `just card header`: notes go below the end marker.
//! Cold-Eyed Selkie {1}{G/U}{G/U}
//! Creature — Merfolk Rogue, 1/1
//!
//! Islandwalk (This creature can't be blocked as long as defending player controls an Island.)
//! Whenever this creature deals combat damage to a player, you may draw that many cards.
// End of the generated card header.
// Provisional (unread 7167ae628ac1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColdEyedSelkie
    .keywords(Keywords::ISLANDWALK)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&may(
            you(),
            &Effect::Draw {
                player: you(),
                count: Amount::Carried,
            },
        )),
    ])
    .card();
