// Generated from the card store by `just card header`: notes go below the end marker.
//! Glamermite {2}{U}
//! Creature — Faerie Rogue, 2/2
//!
//! Flash
//! Flying
//! When this creature enters, choose one —
//! • Tap target creature.
//! • Untap target creature.
// End of the generated card header.
// Provisional (unread f5d838337fc4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Glamermite
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&Effect::Tap(target()), &[TargetSpec::creature()]),
            Mode::new(&Effect::Untap(target()), &[TargetSpec::creature()]),
        ])),
    ])
    .card();
