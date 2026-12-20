// Generated from the card store by `just card header`: notes go below the end marker.
//! Illvoi Galeblade {U}
//! Creature — Jellyfish Warrior, 1/1
//!
//! Flash
//! Flying
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Phase draft aac5aa7b7c7d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IllvoiGaleblade
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
