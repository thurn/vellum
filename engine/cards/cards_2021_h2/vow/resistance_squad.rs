// Generated from the card store by `just card header`: notes go below the end marker.
//! Resistance Squad {2}{W}
//! Creature — Human Soldier, 3/2
//!
//! When this creature enters, if you control another Human, draw a card.
// End of the generated card header.
// Phase draft 433f02b885f7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ResistanceSquad
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Human),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&draw(you(), 1))])
    .card();
