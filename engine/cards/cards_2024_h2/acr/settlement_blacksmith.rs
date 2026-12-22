// Generated from the card store by `just card header`: notes go below the end marker.
//! Settlement Blacksmith {2}{W}
//! Creature — Human Artificer, 3/3
//!
//! When this creature enters, if you control an Equipment, draw a card.
// End of the generated card header.
// Phase draft 9e08655d4921: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SettlementBlacksmith
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&draw(you(), 1))])
    .card();
