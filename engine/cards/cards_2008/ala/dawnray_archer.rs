// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnray Archer {2}{U}
//! Creature — Human Archer, 1/1
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! {W}, {T}: This creature deals 1 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread e932306d164d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DawnrayArcher
    .abilities(&[
        Ability::exalted(),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::AnyOf(&[Filter::Attacking, Filter::Blocking]),
                ]),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(1),
            }),
    ])
    .card();
