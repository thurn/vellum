// Generated from the card store by `just card header`: notes go below the end marker.
//! Pollenbright Druid {1}{G}
//! Creature — Elf Druid, 1/1
//!
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on target creature.
//! • Proliferate. (Choose any number of permanents and/or players, then give each another counter
//! of each kind already there.)
// End of the generated card header.
// Provisional (unread 892a9e8f0f71, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PollenbrightDruid
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &add_counters(target(), CounterKind::PlusOne, 1),
                &[TargetSpec::creature()],
            ),
            Mode::new(&Effect::Proliferate, &[]),
        ])),
    ])
    .card();
