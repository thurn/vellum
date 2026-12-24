// Generated from the card store by `just card header`: notes go below the end marker.
//! Dimir Signet {2}
//! Artifact
//!
//! {1}, {T}: Add {U}{B}.
// End of the generated card header.
// Provisional (unread ef3b7cc1ddb0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DimirSignet
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Blue), Term::one(ManaColor::Black)],
    )])
    .card();
