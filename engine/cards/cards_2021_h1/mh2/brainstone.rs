// Generated from the card store by `just card header`: notes go below the end marker.
//! Brainstone {1}
//! Artifact
//!
//! {2}, {T}, Sacrifice this artifact: Draw three cards, then put two cards from your hand on top of
//! your library in any order.
// End of the generated card header.
// Provisional (unread 558b199c809a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Brainstone
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .joined(&[vellum_card::Join::Then])
            .effect(&sequence(&[draw(you(), 3), put_back(you(), 2)])),
    ])
    .card();
