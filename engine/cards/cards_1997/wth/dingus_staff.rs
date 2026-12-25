// Generated from the card store by `just card header`: notes go below the end marker.
//! Dingus Staff {4}
//! Artifact
//!
//! Whenever a creature dies, this artifact deals 2 damage to that creature's controller.
// End of the generated card header.
// Provisional (unread 4ffde4727579, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DingusStaff
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
        },
    )
    .effect(&deal_damage_to(controller_of(that_card()), 2))])
    .card();
