// Generated from the card store by `just card header`: notes go below the end marker.
//! Fleshmad Steed {1}{B}
//! Creature — Horse, 2/2
//!
//! Whenever another creature dies, tap this creature.
// End of the generated card header.
// Provisional (unread 70b8659515b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FleshmadSteed
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&Effect::Tap(this()))])
    .card();
