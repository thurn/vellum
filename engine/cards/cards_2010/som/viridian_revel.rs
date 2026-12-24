// Generated from the card store by `just card header`: notes go below the end marker.
//! Viridian Revel {1}{G}{G}
//! Enchantment
//!
//! Whenever an artifact is put into an opponent's graveyard from the battlefield, you may draw a
//! card.
// End of the generated card header.
// Provisional (unread c3d57e9982f2, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViridianRevel
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard {
                    from: Some(Zone::Battlefield),
                },
                vellum_card::Subject::A(Filter::Types(Types::ARTIFACT)),
            )
            .whose(Players::EachOpponent)
        },
    )
    .effect(&may(you(), &draw(you(), 1)))])
    .card();
