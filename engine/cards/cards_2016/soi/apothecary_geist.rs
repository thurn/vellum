// Generated from the card store by `just card header`: notes go below the end marker.
//! Apothecary Geist {3}{W}
//! Creature — Spirit, 2/3
//!
//! Flying
//! When this creature enters, if you control another Spirit, you gain 3 life.
// End of the generated card header.
// Phase draft fa7f820a03ca: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ApothecaryGeist
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Spirit),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&gain_life(you(), 3))])
    .card();
