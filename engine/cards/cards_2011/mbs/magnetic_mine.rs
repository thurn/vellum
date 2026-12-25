// Generated from the card store by `just card header`: notes go below the end marker.
//! Magnetic Mine {4}
//! Artifact
//!
//! Whenever another artifact is put into a graveyard from the battlefield, this artifact deals 2
//! damage to that artifact's controller.
// End of the generated card header.
// Provisional (unread 1f0a2c38fa18, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MagneticMine
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::Dies,
                vellum_card::Subject::Another(Filter::Types(Types::ARTIFACT)),
            )
        },
    )
    .effect(&deal_damage_to(controller_of(that_card()), 2))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Artifact))])])
    .card();
