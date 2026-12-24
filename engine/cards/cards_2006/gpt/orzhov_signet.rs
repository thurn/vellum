// Generated from the card store by `just card header`: notes go below the end marker.
//! Orzhov Signet {2}
//! Artifact
//!
//! {1}, {T}: Add {W}{B}.
// End of the generated card header.
// Provisional (unread de27a1031b7c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrzhovSignet
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::White), Term::one(ManaColor::Black)],
    )])
    .card();
