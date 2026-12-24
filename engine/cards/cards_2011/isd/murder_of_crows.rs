// Generated from the card store by `just card header`: notes go below the end marker.
//! Murder of Crows {3}{U}{U}
//! Creature — Bird, 4/4
//!
//! Flying
//! Whenever another creature dies, you may draw a card. If you do, discard a card.
// End of the generated card header.
// Provisional (unread 3561ce44af7a, rulings, ui): `just set debt` says what is left to settle.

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
