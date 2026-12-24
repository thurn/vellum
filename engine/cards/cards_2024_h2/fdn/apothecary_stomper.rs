// Generated from the card store by `just card header`: notes go below the end marker.
//! Apothecary Stomper {4}{G}{G}
//! Creature — Elephant, 4/4
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! When this creature enters, choose one —
//! • Put two +1/+1 counters on target creature you control.
//! • You gain 4 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApothecaryStomper
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 2),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )],
            ),
            Mode::new(&gain_life(you(), 4), &[]),
        ])),
    ])
    .card();
