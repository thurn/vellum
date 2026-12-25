// Generated from the card store by `just card header`: notes go below the end marker.
//! Simic Signet {2}
//! Artifact
//!
//! {1}, {T}: Add {G}{U}.
// End of the generated card header.
// Provisional (unread 8bb409dcfde6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SimicSignet
    .abilities(&[Ability::mana_of(
        Cost::of(mana("{1}"), &[CostPart::TAP]),
        &[Term::one(ManaColor::Green), Term::one(ManaColor::Blue)],
    )])
    .card();
