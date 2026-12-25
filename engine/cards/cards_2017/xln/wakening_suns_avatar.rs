// Generated from the card store by `just card header`: notes go below the end marker.
//! Wakening Sun's Avatar {5}{W}{W}{W}
//! Creature — Dinosaur Avatar, 7/7
//!
//! When this creature enters, if you cast it from your hand, destroy all non-Dinosaur creatures.
// End of the generated card header.
// Provisional (unread 60dec297cde1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakeningSunsAvatar
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
        .effect(&destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Dinosaur)),
        ]))))])
    .card();
