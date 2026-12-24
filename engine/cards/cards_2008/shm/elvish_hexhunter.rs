// Generated from the card store by `just card header`: notes go below the end marker.
//! Elvish Hexhunter {G/W}
//! Creature — Elf Shaman, 1/1
//!
//! {G/W}, {T}, Sacrifice this creature: Destroy target enchantment.
// End of the generated card header.
// Phase draft 1a88717e45b0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
