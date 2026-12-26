// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreadhound {4}{B}{B}
//! Creature — Demon Dog, 6/6
//!
//! When this creature enters, mill three cards. (Put the top three cards of your library into your
//! graveyard.)
//! Whenever a creature dies or a creature card is put into a graveyard from a library, each
//! opponent loses 1 life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const PUT_FROM_LIBRARY: Trigger = Trigger::of(
    TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Library),
    },
    Subject::A(Filter::Types(Types::CREATURE)),
);

static DIES_OR_MILLED: Trigger = Trigger::of(
    TriggerEvent::Dies,
    Subject::A(Filter::Types(Types::CREATURE)),
)
.also(&PUT_FROM_LIBRARY);

pub static CARD: CardDef = Printed::Dreadhound
    .abilities(&[
        when_enters(&mill(you(), 3)),
        Ability::triggered(&DIES_OR_MILLED).effect(&lose_life(each_opponent(), 1)),
    ])
    .card();
