// Generated from the card store by `just card header`: notes go below the end marker.
//! Conch Horn {2}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Draw two cards, then put a card from your hand on top of your
//! library.
// End of the generated card header.
// Provisional (unread eda4768758ca, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ConchHorn
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&sequence(&[draw(you(), 2), put_back(you(), 1)])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
