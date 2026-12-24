// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacellum Archers {2}{G}
//! Creature — Elf Archer, 2/3
//!
//! {R}{W}, {T}: This creature deals 2 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 39e10d3972a5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SacellumArchers
    .abilities(&[
        Ability::activated(Cost::of(mana("{R}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            }),
    ])
    .card();
