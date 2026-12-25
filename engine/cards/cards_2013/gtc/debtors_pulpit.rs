// Generated from the card store by `just card header`: notes go below the end marker.
//! Debtor's Pulpit {4}{W}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "{T}: Tap target creature."
// End of the generated card header.
// Provisional (unread 7d8f357b2628, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DebtorsPulpit
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::creature())
        .effect(&Effect::Tap(target()))])
    .card();
