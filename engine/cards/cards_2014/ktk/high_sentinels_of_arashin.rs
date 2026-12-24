// Generated from the card store by `just card header`: notes go below the end marker.
//! High Sentinels of Arashin {3}{W}
//! Creature — Bird Soldier, 3/4
//!
//! Flying
//! This creature gets +1/+1 for each other creature you control with a +1/+1 counter on it.
//! {3}{W}: Put a +1/+1 counter on target creature.
// End of the generated card header.
// Provisional (unread 0e3a2f4beac0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighSentinelsOfArashin
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    with_counter(CounterKind::PlusOne),
                ])))),
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    with_counter(CounterKind::PlusOne),
                ])))),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::mana(mana("{3}{W}")))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
