// Generated from the card store by `just card header`: notes go below the end marker.
//! Waterlogged Grove
//! Land
//!
//! {T}, Pay 1 life: Add {G} or {U}.
//! {1}, {T}, Sacrifice this land: Draw a card.
// End of the generated card header.
// Provisional (unread 8b8a1c3cff73, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WaterloggedGrove
    .abilities(&[
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet {
                colors: 0b01_0010,
                amount: 1,
            },
        ),
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&draw(you(), 1)),
    ])
    .card();
