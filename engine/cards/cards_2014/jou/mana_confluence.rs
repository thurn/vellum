// Generated from the card store by `just card header`: notes go below the end marker.
//! Mana Confluence
//! Land
//!
//! {T}, Pay 1 life: Add one mana of any color.
// End of the generated card header.
// Provisional (unread 49cc65d4422f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ManaConfluence
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
        ManaSet::any_color(1),
    )])
    .card();
