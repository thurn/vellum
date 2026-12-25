// Generated from the card store by `just card header`: notes go below the end marker.
//! Godtoucher {3}{G}
//! Creature — Elf Cleric, 2/2
//!
//! {1}{W}, {T}: Prevent all damage that would be dealt to target creature with power 5 or greater
//! this turn.
// End of the generated card header.
// Provisional (unread 9d25f4ba4d97, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Godtoucher
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), power_at_least(5)]),
            ))
            .effect(&prevent_damage(
                Recipients::Permanents(target()),
                Prevention::All,
                None,
                PreventSide::To,
                false,
            )),
    ])
    .card();
