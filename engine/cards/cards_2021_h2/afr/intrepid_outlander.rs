// Generated from the card store by `just card header`: notes go below the end marker.
//! Intrepid Outlander {1}{G}
//! Creature — Orc Ranger, 2/3
//!
//! Reach
//! Pack tactics — Whenever this creature attacks, if you attacked with creatures with total power 6
//! or greater this combat, venture into the dungeon. (Enter the first room or advance to the next
//! room.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IntrepidOutlander
    .keywords(Keywords::REACH)
    .abilities(&[pack_tactics(&venture(you()))])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
