// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Islet
//! Land
//!
//! {T}, Pay 1 life: Add {U} or {R}.
//! {1}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Provisional (unread c666f1a27d51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryIslet
    .abilities(&[
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet {
                colors: 0b00_1010,
                amount: 1,
            },
        ),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
