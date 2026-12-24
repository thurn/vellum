// Generated from the card store by `just card header`: notes go below the end marker.
//! Fettergeist {2}{U}
//! Creature — Spirit, 3/4
//!
//! Flying
//! At the beginning of your upkeep, sacrifice this creature unless you pay {1} for each other
//! creature you control.
// End of the generated card header.
// Phase draft 244a7aec1d59: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fettergeist
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::part(&CostPart::GenericFor(&Amount::Count(&Objects::Other(
                &permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
            )))),
        )),
    ])
    .card();
