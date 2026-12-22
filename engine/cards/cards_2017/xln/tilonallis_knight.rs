// Generated from the card store by `just card header`: notes go below the end marker.
//! Tilonalli's Knight {1}{R}
//! Creature — Human Knight, 2/2
//!
//! Whenever this creature attacks, if you control a Dinosaur, this creature gets +1/+1 until end of
//! turn.
// End of the generated card header.
// Phase draft bf0780604e75: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TilonallisKnight
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Dinosaur),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ))])
    .card();
