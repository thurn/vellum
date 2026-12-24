// Generated from the card store by `just card header`: notes go below the end marker.
//! Secret Door {U}
//! Artifact Creature — Wall, 0/4
//!
//! Defender
//! {4}{U}: Venture into the dungeon. Activate only as a sorcery. (Enter the first room or advance
//! to the next room.)
// End of the generated card header.
// Provisional (unread 16d340ea0162, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SecretDoor
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::mana(mana("{4}{U}")))
        .as_a_sorcery()
        .effect(&venture(you()))])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
