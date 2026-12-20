// Generated from the card store by `just card header`: notes go below the end marker.
//! Murder of Crows {3}{U}{U}
//! Creature — Bird, 4/4
//!
//! Flying
//! Whenever another creature dies, you may draw a card. If you do, discard a card.
// End of the generated card header.
// Phase draft 3561ce44af7a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MurderOfCrows
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&sequence(&[
        may(you(), &draw(you(), 1)),
        if_then(Condition::Did, &discard(you(), 1)),
    ]))])
    .card();
