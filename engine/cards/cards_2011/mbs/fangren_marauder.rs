// Generated from the card store by `just card header`: notes go below the end marker.
//! Fangren Marauder {5}{G}
//! Creature — Beast, 5/5
//!
//! Whenever an artifact is put into a graveyard from the battlefield, you may gain 5 life.
// End of the generated card header.
// Provisional (unread ebbc3aad6296, rulings, ui): `just set debt` says what is left to settle.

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
