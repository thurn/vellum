// Generated from the card store by `just card header`: notes go below the end marker.
//! Ephara's Radiance {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{1}{W}, {T}: You gain 3 life."
// End of the generated card header.
// Phase draft ea578a7c88a0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EpharasRadiance
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP])).effect(&gain_life(you(), 3)),
    ])
    .card();
