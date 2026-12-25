// Generated from the card store by `just card header`: notes go below the end marker.
//! Avatar of the Resolute {G}{G}
//! Creature — Avatar, 3/2
//!
//! Reach, trample
//! This creature enters with a +1/+1 counter on it for each other creature you control with a +1/+1
//! counter on it.
// End of the generated card header.
// Provisional (unread aab2b98ea93e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvatarOfTheResolute
    .keywords(Keywords::REACH.union(Keywords::TRAMPLE))
    .abilities(&[Ability::replacing(&Replacement::enters_with_counters(
        CounterKind::PlusOne,
        &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            with_counter(CounterKind::PlusOne),
        ])))),
    ))])
    .card();
