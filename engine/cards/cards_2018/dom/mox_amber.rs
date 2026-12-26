// Generated from the card store by `just card header`: notes go below the end marker.
//! Mox Amber {0}
//! Legendary Artifact
//!
//! {T}: Add one mana of any color among legendary creatures and planeswalkers you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoxAmber
    .abilities(&[Ability::mana_of(
        Cost::TAP,
        &[Term::colors_among(&Filter::All(&[
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
            yours(),
            Filter::Supertypes(Supertypes::LEGENDARY),
        ]))],
    )])
    .card();
