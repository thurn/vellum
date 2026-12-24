// Generated from the card store by `just card header`: notes go below the end marker.
//! Hooded Assassin {2}{B}
//! Creature — Human Assassin, 1/2
//!
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on this creature.
//! • Destroy target creature that was dealt damage this turn.
// End of the generated card header.
// Provisional (unread 66753824b063, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HoodedAssassin
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
            Mode::new(
                &destroy(target()),
                &[TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::DealtDamageThisTurn]),
                )],
            ),
        ])),
    ])
    .card();
