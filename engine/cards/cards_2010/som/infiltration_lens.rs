// Generated from the card store by `just card header`: notes go below the end marker.
//! Infiltration Lens {1}
//! Artifact — Equipment
//!
//! Whenever equipped creature becomes blocked by a creature, you may draw two cards.
//! Equip {1}
// End of the generated card header.
// Provisional (unread 1ff583d97e5d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InfiltrationLens
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesBlocked {
                        by: Some(&Filter::Types(Types::CREATURE)),
                    },
                    vellum_card::Subject::AttachedTo,
                )
            },
        )
        .effect(&may(you(), &draw(you(), 2))),
        Ability::equip(mana("{1}")),
    ])
    .card();
