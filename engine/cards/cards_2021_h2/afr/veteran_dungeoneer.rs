// Generated from the card store by `just card header`: notes go below the end marker.
//! Veteran Dungeoneer {3}{W}
//! Creature — Human Warrior, 3/4
//!
//! When this creature enters, venture into the dungeon. (Enter the first room or advance to the
//! next room.)
// End of the generated card header.
// Provisional (unread e791806c8fb7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VeteranDungeoneer
    .abilities(&[when_enters(&venture(you()))])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
