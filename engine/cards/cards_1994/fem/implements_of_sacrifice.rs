// Generated from the card store by `just card header`: notes go below the end marker.
//! Implements of Sacrifice {2}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Add two mana of any one color.
// End of the generated card header.
// Provisional (unread 4923627d006f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImplementsOfSacrifice
    .abilities(&[Ability::mana(
        Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]),
        ManaSet::any_color(2),
    )])
    .card();
