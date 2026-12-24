// Generated from the card store by `just card header`: notes go below the end marker.
//! Selesnya Signet {2}
//! Artifact
//!
//! {1}, {T}: Add {G}{W}.
// End of the generated card header.
// Provisional (unread 4f3eb865a4de, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SelesnyaSignet
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Green), Term::one(ManaColor::White)],
    )])
    .card();
