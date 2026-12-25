// Generated from the card store by `just card header`: notes go below the end marker.
//! Sungrass Prairie
//! Land
//!
//! {1}, {T}: Add {G}{W}.
// End of the generated card header.
// Provisional (unread 7c16d3dba82d, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SungrassPrairie
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Green), Term::one(ManaColor::White)],
    )])
    .card();
