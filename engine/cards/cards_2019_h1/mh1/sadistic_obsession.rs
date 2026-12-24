// Generated from the card store by `just card header`: notes go below the end marker.
//! Sadistic Obsession {3}{B}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has "{B}, {T}: Put a -1/-1 counter on target creature."
// End of the generated card header.
// Provisional (unread 9c53887a880e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SadisticObsession
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(
        &[Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::MinusOne, 1))],
    )
    .card();
