// Generated from the card store by `just card header`: notes go below the end marker.
//! Heart Warden {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {G}.
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Phase draft 6d2850849b8e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartWarden
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
