// Generated from the card store by `just card header`: notes go below the end marker.
//! Mortuary {3}{B}
//! Enchantment
//!
//! Whenever a creature is put into your graveyard from the battlefield, put that card on top of
//! your library.
// End of the generated card header.
// Provisional (unread c5f8a107e79a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Mortuary
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard {
                    from: Some(Zone::Battlefield),
                },
                vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
            )
            .whose(Players::You)
        },
    )
    .effect(&put_into_library(that_card(), LibraryPosition::Top))])
    .card();
