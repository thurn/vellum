// Generated from the card store by `just card header`: notes go below the end marker.
//! Angel of the Dire Hour {5}{W}{W}
//! Creature — Angel, 5/4
//!
//! Flash
//! Flying
//! When this creature enters, if you cast it from your hand, exile all attacking creatures.
// End of the generated card header.
// Provisional (unread 20c813ad8b2c, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngelOfTheDireHour
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
        .effect(&exile(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Attacking,
        ]))))])
    .card();
