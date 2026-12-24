// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Hexhunter {G/W}
//! Creature — Elf Shaman, 1/1
//!
//! {G/W}, {T}, Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Provisional (unread 1a88717e45b0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ElvishHexhunter
    .abilities(&[Ability::activated(Cost::of(
        mana("{G/W}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::one(
        TargetKind::Permanent,
        Filter::Types(Types::ENCHANTMENT),
    ))
    .effect(&destroy(target()))])
    .card();
