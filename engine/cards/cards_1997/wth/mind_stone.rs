// Generated from the card store by `just card header`: notes go below the end marker.
//! Mind Stone {2}
//! Artifact
//!
//! {T}: Add {C}.
//! {1}, {T}, Sacrifice this artifact: Draw a card.
// End of the generated card header.
// Provisional (unread 171e30aa3a06, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MindStone
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
