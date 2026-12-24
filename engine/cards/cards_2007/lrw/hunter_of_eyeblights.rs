// Generated from the card store by `just card header`: notes go below the end marker.
//! Hunter of Eyeblights {3}{B}{B}
//! Creature — Elf Assassin, 3/3
//!
//! When this creature enters, put a +1/+1 counter on target creature you don't control.
//! {2}{B}, {T}: Destroy target creature with a counter on it.
// End of the generated card header.
// Provisional (unread 4567b6a082eb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HunterOfEyeblights
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::of(mana("{2}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), with_any_counter()]),
            ))
            .effect(&destroy(target())),
    ])
    .card();
