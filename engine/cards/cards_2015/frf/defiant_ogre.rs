// Generated from the card store by `just card header`: notes go below the end marker.
//! Defiant Ogre {5}{R}
//! Creature — Ogre Warrior, 3/5
//!
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on this creature.
//! • Destroy target artifact.
// End of the generated card header.
// Provisional (unread 84cf2e8ff677, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DefiantOgre
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::Types(Types::ARTIFACT),
                )],
            ),
        ])),
    ])
    .card();
