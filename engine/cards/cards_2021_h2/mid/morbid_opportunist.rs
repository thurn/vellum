// Generated from the card store by `just card header`: notes go below the end marker.
//! Morbid Opportunist {2}{B}
//! Creature — Human Rogue, 1/3
//!
//! Whenever one or more other creatures die, draw a card. This ability triggers only once each
//! turn.
// End of the generated card header.
// Provisional (unread bf02dab635d9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MorbidOpportunist
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
            .batched()
        },
    )
    .triggers_once_each_turn()
    .effect(&draw(you(), 1))])
    .card();
