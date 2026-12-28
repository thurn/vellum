// Generated from the card store by `just card header`: notes go below the end marker.
//! Photon, Mighty Marvel {3}{R}
//! Legendary Creature — Human Hero, 2/4
//!
//! Flying
//! Whenever Photon deals combat damage to a player, add that much mana of any one color. Until end
//! of turn, you don't lose this mana as steps and phases end.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhotonMightyMarvel
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(
            &add_kept_mana_of_one_color(you(), Amount::Carried, Duration::EndOfTurn),
        ),
    ])
    .card();
