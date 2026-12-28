// Generated from the card store by `just card header`: notes go below the end marker.
//! Fecundity {2}{G}
//! Enchantment
//!
//! Whenever a creature dies, that creature's controller may draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const DIES: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::Types(Types::CREATURE)),
);

pub static CARD: CardDef = Printed::Fecundity
    .abilities(&[Ability::triggered(&DIES).effect(&may(
        controller_of(Objects::TriggeredOn),
        &draw(controller_of(Objects::TriggeredOn), 1),
    ))])
    .card();
