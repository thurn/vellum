// Generated from the card store by `just card header`: notes go below the end marker.
//! Dungeon Map {3}
//! Artifact
//!
//! {T}: Add {C}.
//! {3}, {T}: Venture into the dungeon. Activate only as a sorcery. (Enter the first room or advance
//! to the next room.)
// End of the generated card header.
// Provisional (unread 5ca8e0c36406, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DungeonMap
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .effect(&venture(you())),
    ])
    .card()
    .creating(&[
        &crate::tafr::lost_mine_of_phandelver::CARD,
        &crate::tafr::dungeon_of_the_mad_mage::CARD,
        &crate::tafr::tomb_of_annihilation::CARD,
    ]);
