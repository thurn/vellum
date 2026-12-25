// Generated from the card store by `just card header`: notes go below the end marker.
//! Proud Pack-Rhino {2}{W}
//! Creature — Rhino, 3/3
//!
//! When this creature enters, choose one —
//! • Put a shield counter on target permanent. (If it would be dealt damage or destroyed, remove a
//! shield counter from it instead.)
//! • Proliferate. (Choose any number of permanents and/or players, then give each another counter
//! of each kind already there.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ProudPackRhino
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(
                &add_counters(target(), CounterKind::Shield, 1),
                &[TargetSpec::one(TargetKind::Permanent, Filter::Any)],
            ),
            Mode::new(&Effect::Proliferate, &[]),
        ])),
    ])
    .card();
