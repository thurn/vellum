// Generated from the card store by `just card header`: notes go below the end marker.
//! Squad Captain {4}{W}
//! Creature — Human Soldier, 2/2
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! This creature enters with a +1/+1 counter on it for each other creature you control.
// End of the generated card header.
// Provisional (unread e7f54ac33852, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SquadCaptain
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])))),
    ))])
    .card();
