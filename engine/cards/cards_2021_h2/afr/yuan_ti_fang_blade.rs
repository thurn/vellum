// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuan-Ti Fang-Blade {2}{B}
//! Creature — Snake Rogue, 2/2
//!
//! Deathtouch
//! Whenever this creature deals combat damage to a player, venture into the dungeon. (Enter the
//! first room or advance to the next room.)
// End of the generated card header.
// Provisional (unread dffaf25c9e34, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YuanTiFangBlade
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&venture(you())),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
