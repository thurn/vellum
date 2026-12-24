// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Lens {3}
//! Artifact
//!
//! {T}, Pay 1 life: Add one mana of any color.
// End of the generated card header.
// Provisional (unread ab9871ecf649, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhyrexianLens
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
        ManaSet::any_color(1),
    )])
    .card();
