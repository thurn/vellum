// Generated from the card store by `just card header`: notes go below the end marker.
//! Dawnray Archer {2}{U}
//! Creature — Human Archer, 1/1
//!
//! Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of
//! turn.)
//! {W}, {T}: This creature deals 1 damage to target attacking or blocking creature.
// End of the generated card header.
// Phase draft e932306d164d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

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
