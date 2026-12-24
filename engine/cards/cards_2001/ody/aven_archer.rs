// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Archer {3}{W}{W}
//! Creature — Bird Soldier Archer, 2/2
//!
//! Flying
//! {2}{W}, {T}: This creature deals 2 damage to target attacking or blocking creature.
// End of the generated card header.
// Provisional (unread 903ce2f4b968, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenArcher
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{W}"), &[CostPart::TAP]))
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
