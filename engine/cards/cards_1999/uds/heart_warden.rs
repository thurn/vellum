// Generated from the card store by `just card header`: notes go below the end marker.
//! Heart Warden {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! {T}: Add {G}.
//! {2}, Sacrifice this creature: Draw a card.
// End of the generated card header.
// Provisional (unread 6d2850849b8e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HeartWarden
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE])).effect(&draw(you(), 1)),
    ])
    .card();
