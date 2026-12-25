// Generated from the card store by `just card header`: notes go below the end marker.
//! Dingus Egg {4}
//! Artifact
//!
//! Whenever a land is put into a graveyard from the battlefield, this artifact deals 2 damage to
//! that land's controller.
// End of the generated card header.
// Provisional (unread e6eb0ef4fe2d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DingusEgg
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::A(Filter::Types(Types::LAND)),
            )
        },
    )
    .effect(&deal_damage_to(controller_of(that_card()), 2))])
    .card();
