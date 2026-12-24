// Generated from the card store by `just card header`: notes go below the end marker.
//! Ephara's Radiance {W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{1}{W}, {T}: You gain 3 life."
// End of the generated card header.
// Provisional (unread ea578a7c88a0, rulings, ui): `just set debt` says what is left to settle.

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
