// Generated from the card store by `just card header`: notes go below the end marker.
//! Planar Void {B}
//! Enchantment
//!
//! Whenever another card is put into a graveyard from anywhere, exile that card.
// End of the generated card header.
// Provisional (unread e41a15cc16dc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PlanarVoid
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                vellum_card::Subject::Another(Filter::Any),
            )
            .whose(Players::EachPlayer)
        },
    )
    .effect(&exile(that_card()))])
    .card();
