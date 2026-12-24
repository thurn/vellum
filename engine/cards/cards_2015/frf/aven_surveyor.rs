// Generated from the card store by `just card header`: notes go below the end marker.
//! Aven Surveyor {3}{U}{U}
//! Creature — Bird Scout, 2/2
//!
//! Flying
//! When this creature enters, choose one —
//! • Put a +1/+1 counter on this creature.
//! • Return target creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 6b6afc7228a8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvenSurveyor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&add_counters(this(), CounterKind::PlusOne, 1), &[]),
            Mode::new(&return_to_hand(target()), &[TargetSpec::creature()]),
        ])),
    ])
    .card();
