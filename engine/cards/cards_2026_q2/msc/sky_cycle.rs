// Generated from the card store by `just card header`: notes go below the end marker.
//! Sky Cycle {4}{R}
//! Artifact — Vehicle, 4/3
//!
//! Flying
//! When this Vehicle enters, it deals X damage to up to one target creature, where X is twice the
//! number of Vehicles you control.
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (unread 666094018dc7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyCycle
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Times(
                    2,
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Vehicle),
                        Filter::Whose(&Players::You),
                    ]))),
                ),
            }),
        Ability::crew(2),
    ])
    .card();
