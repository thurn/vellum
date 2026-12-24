// Generated from the card store by `just card header`: notes go below the end marker.
//! Guildpact Informant {2}{U}
//! Creature — Faerie Rogue, 1/1
//!
//! Flying
//! Whenever this creature deals combat damage to a player or planeswalker, proliferate. (Choose any
//! number of permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (unread b0d3564d72b3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GuildpactInformant
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER)
            .effect(&Effect::Proliferate),
    ])
    .card();
