// Generated from the card store by `just card header`: notes go below the end marker.
//! Implements of Sacrifice {2}
//! Artifact
//!
//! {1}, {T}, Sacrifice this artifact: Add two mana of any one color.
// End of the generated card header.
// Phase draft 4923627d006f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ImplementsOfSacrifice
    .abilities(&[Ability::mana(
        Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::SACRIFICE]),
        ManaSet::any_color(2),
    )])
    .card();
