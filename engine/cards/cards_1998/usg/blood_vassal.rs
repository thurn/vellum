// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Vassal {2}{B}
//! Creature — Thrull, 2/2
//!
//! Sacrifice this creature: Add {B}{B}.
// End of the generated card header.
// Provisional (unread 66aef9a69264, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodVassal
    .abilities(&[Ability::mana(
        Cost::of_parts(&[CostPart::SACRIFICE]),
        ManaSet::of(ManaColor::Black, 2),
    )])
    .card();
