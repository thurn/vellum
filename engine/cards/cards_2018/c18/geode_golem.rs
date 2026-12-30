// Generated from the card store by `just card header`: notes go below the end marker.
//! Geode Golem {5}
//! Artifact Creature — Golem, 5/3
//!
//! Trample
//! Whenever this creature deals combat damage to a player, you may cast your commander from the
//! command zone without paying its mana cost. (You still pay any additional costs.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeodeGolem
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .effect(&may_cast_free(you(), your_commander_in_command_zone())),
    ])
    .card();
