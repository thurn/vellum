// Generated from the card store by `just card header`: notes go below the end marker.
//! Ankh of Mishra {2}
//! Artifact
//!
//! Whenever a land enters, this artifact deals 2 damage to that land's controller.
// End of the generated card header.
// Provisional (unread 05321bd2d6c3, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AnkhOfMishra
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Enters,
                vellum_card::Subject::A(Filter::Types(Types::LAND)),
            )
        },
    )
    .effect(&deal_damage_to(controller_of(that_card()), 2))])
    .card();
