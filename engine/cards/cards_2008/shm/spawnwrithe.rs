// Generated from the card store by `just card header`: notes go below the end marker.
//! Spawnwrithe {2}{G}
//! Creature — Elemental, 2/2
//!
//! Trample
//! Whenever this creature deals combat damage to a player, create a token that's a copy of this
//! creature.
// End of the generated card header.
// Provisional (unread 772ab1837f3f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Spawnwrithe
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&create_copy(you(), this())),
    ])
    .card();
