// Generated from the card store by `just card header`: notes go below the end marker.
//! Reiver Demon {4}{B}{B}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying
//! When this creature enters, if you cast it from your hand, destroy all nonartifact, nonblack
//! creatures. They can't be regenerated.
// End of the generated card header.
// Provisional (unread 6ca640e70de6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReiverDemon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
        .effect(&destroy_without_regeneration(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Types(Types::ARTIFACT)),
            Filter::Not(&Filter::Colors(Colors::BLACK)),
        ]))))])
    .card();
