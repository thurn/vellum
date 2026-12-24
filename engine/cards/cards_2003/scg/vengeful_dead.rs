// Generated from the card store by `just card header`: notes go below the end marker.
//! Vengeful Dead {3}{B}
//! Creature — Zombie, 3/2
//!
//! Whenever this creature or another Zombie dies, each opponent loses 1 life.
// End of the generated card header.
// Provisional (unread 9f40b32c205f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VengefulDead
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::ThisOr(Filter::Subtype(Subtype::Zombie)),
            )
        },
    )
    .effect(&lose_life(each_opponent(), 1))])
    .card();
