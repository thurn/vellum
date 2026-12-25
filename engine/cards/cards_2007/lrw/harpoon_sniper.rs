// Generated from the card store by `just card header`: notes go below the end marker.
//! Harpoon Sniper {2}{W}
//! Creature — Merfolk Archer, 2/2
//!
//! {W}, {T}: This creature deals X damage to target attacking or blocking creature, where X is the
//! number of Merfolk you control.
// End of the generated card header.
// Provisional (unread 6548f3fb3eca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HarpoonSniper
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Merfolk),
                    Filter::Whose(&Players::You),
                ]))),
            })],
    )
    .card();
