// Generated from the card store by `just card header`: notes go below the end marker.
//! Izzet Signet {2}
//! Artifact
//!
//! {1}, {T}: Add {U}{R}.
// End of the generated card header.
// Provisional (unread aa5e91307427, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::IzzetSignet
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Blue), Term::one(ManaColor::Red)],
    )])
    .card();
