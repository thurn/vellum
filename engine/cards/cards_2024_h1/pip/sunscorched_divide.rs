// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunscorched Divide
//! Land
//!
//! {1}, {T}: Add {R}{W}.
// End of the generated card header.
// Provisional (unread a959ae26229c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunscorchedDivide
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Red), Term::one(ManaColor::White)],
    )])
    .card();
