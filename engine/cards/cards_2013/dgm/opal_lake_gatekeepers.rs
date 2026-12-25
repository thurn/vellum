// Generated from the card store by `just card header`: notes go below the end marker.
//! Opal Lake Gatekeepers {3}{U}
//! Creature — Vedalken Soldier, 2/4
//!
//! When this creature enters, if you control two or more Gates, you may draw a card.
// End of the generated card header.
// Provisional (unread 635f85043647, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OpalLakeGatekeepers
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Subtype(Subtype::Gate),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        ))
        .effect(&may(you(), &draw(you(), 1)))])
    .card();
