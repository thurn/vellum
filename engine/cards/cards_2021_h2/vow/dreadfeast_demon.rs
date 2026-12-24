// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadfeast Demon {5}{B}{B}
//! Creature — Demon, 6/6
//!
//! Flying
//! At the beginning of your end step, sacrifice a non-Demon creature. If you do, create a token
//! that's a copy of this creature.
// End of the generated card header.
// Provisional (unread 4440f740c086, rulings, ui): `just set debt` says what is left to settle.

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
