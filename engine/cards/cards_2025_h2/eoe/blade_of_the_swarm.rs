// Generated from the card store by `just card header`: notes go below the end marker.
//! Blade of the Swarm {3}{B}
//! Creature — Insect Assassin, 3/1
//!
//! When this creature enters, choose one —
//! • Put two +1/+1 counters on this creature.
//! • Put target exiled card with warp on the bottom of its owner's library.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BladeOfTheSwarm
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&add_counters(Objects::This, CounterKind::PlusOne, 2), &[]),
            Mode::new(
                &put_into_library(target(), LibraryPosition::Bottom),
                &[TargetSpec::exiled_card(Filter::HasWarp)],
            ),
        ])),
    ])
    .card();
