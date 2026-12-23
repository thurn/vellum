// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadfeast Demon {5}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying
//! At the beginning of your end step, sacrifice a non-Demon creature. If you do, create a token
//! that's a copy of this creature.
// End of the generated card header.
// Phase draft 4440f740c086: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreadfeastDemon
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            sacrifice_chosen(
                you(),
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Demon)),
                ]),
                1,
            ),
            if_then(Condition::Did, &create_copy(you(), this())),
        ])),
    ])
    .card();
