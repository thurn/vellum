// Generated from the card store by `just card header`: notes go below the end marker.
//! Haazda Vigilante {4}{W}
//! Creature — Giant Soldier, 4/4
//!
//! Whenever this creature enters or attacks, put a +1/+1 counter on target creature you control
//! with power 2 or less.
// End of the generated card header.
// Provisional (unread 3e795974e328, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = add_counters(target(), CounterKind::PlusOne, 1);

pub static CARD: CardDef = Printed::HaazdaVigilante
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(2),
                ]),
            ))
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    power_at_most(2),
                ]),
            ))
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .card();
