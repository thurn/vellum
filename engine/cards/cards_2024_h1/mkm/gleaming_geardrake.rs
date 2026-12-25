// Generated from the card store by `just card header`: notes go below the end marker.
//! Gleaming Geardrake {U}{R}
//! Artifact Creature — Drake, 1/1
//!
//! Flying
//! When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2},
//! Sacrifice this token: Draw a card.")
//! Whenever you sacrifice an artifact, put a +1/+1 counter on this creature.
// End of the generated card header.
// Provisional (unread 318c43c7f172, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::GleamingGeardrake
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&investigate()),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::You,
                    vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
                )
            },
        )
        .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
