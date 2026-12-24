// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Ally {3}{W}{W}
//! Creature — Angel, 3/3
//!
//! Flying
//! Whenever this creature attacks, venture into the dungeon. (Enter the first room or advance to
//! the next room.)
// End of the generated card header.
// Provisional (unread 6a570cf8e26a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarAlly
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&venture(you()))])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
