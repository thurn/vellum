// Generated from the card store by `just card header`: notes go below the end marker.
//! Clattering Skeletons {3}{B}
//! Creature — Skeleton, 4/3
//!
//! When this creature dies, venture into the dungeon. (Enter the first room or advance to the next
//! room.)
// End of the generated card header.
// Provisional (unread 2a86fa8fdf69, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ClatteringSkeletons
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&venture(you()))])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
