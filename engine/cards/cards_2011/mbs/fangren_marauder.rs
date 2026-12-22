// Generated from the card store by `just card header`: notes go below the end marker.
//! Fangren Marauder {5}{G}
//! Creature — Beast, 5/5
//!
//! Whenever an artifact is put into a graveyard from the battlefield, you may gain 5 life.
// End of the generated card header.
// Phase draft ebbc3aad6296: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FangrenMarauder
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
            )
        },
    )
    .effect(&may(you(), &gain_life(you(), 5)))])
    .card();
