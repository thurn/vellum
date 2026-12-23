// Generated from the card store by `just card header`: notes go below the end marker.
//! Blightsoil Druid {1}{B}
//! Creature — Elf Druid, 1/2
//!
//! {T}, Pay 1 life: Add {G}.
// End of the generated card header.
// Phase draft 00eade57ec45: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightsoilDruid
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
        ManaSet::one(ManaColor::Green),
    )])
    .card();
