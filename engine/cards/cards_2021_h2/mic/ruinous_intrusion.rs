// Generated from the card store by `just card header`: notes go below the end marker.
//! Ruinous Intrusion {3}{G}
//! Instant
//!
//! Exile target artifact or enchantment. Put X +1/+1 counters on target creature you control, where
//! X is the mana value of the permanent exiled this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RuinousIntrusion
    .abilities(&[Ability::spell()
        .where_x()
        .targeting(&[
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&sequence(&[
            exile(target()),
            Effect::AddCounters {
                objects: nth_target(1),
                kind: CounterKind::PlusOne,
                count: Amount::ManaValue(target()),
            },
        ]))])
    .card();
