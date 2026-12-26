// Generated from the card store by `just card header`: notes go below the end marker.
//! Banewhip Punisher {2}{B}
//! Creature — Human Warrior, 2/2
//!
//! When this creature enters, you may put a -1/-1 counter on target creature.
//! {B}, Sacrifice this creature: Destroy target creature that has a -1/-1 counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BanewhipPunisher
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::creature())
            .effect(&may(
                you(),
                &add_counters(target(), CounterKind::MinusOne, 1),
            )),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::WithCounter(Some(CounterKind::MinusOne)),
                ]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
