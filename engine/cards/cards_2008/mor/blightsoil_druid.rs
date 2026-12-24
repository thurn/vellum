// Generated from the card store by `just card header`: notes go below the end marker.
//! Blightsoil Druid {1}{B}
//! Creature — Elf Druid, 1/2
//!
//! {T}, Pay 1 life: Add {G}.
// End of the generated card header.
// Provisional (unread 00eade57ec45, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BlightsoilDruid
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
        ManaSet::one(ManaColor::Green),
    )])
    .card();
