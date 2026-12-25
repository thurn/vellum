// Generated from the card store by `just card header`: notes go below the end marker.
//! Zalto, Fire Giant Duke {3}{R}{R}
//! Legendary Creature — Giant Barbarian, 7/3
//!
//! Trample
//! Whenever Zalto is dealt damage, venture into the dungeon. (Enter the first room or advance to
//! the next room.)
// End of the generated card header.
// Provisional (unread e714c21a5595, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZaltoFireGiantDuke
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::triggered(&Trigger::IS_DEALT_DAMAGE).effect(&venture(you()))])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
