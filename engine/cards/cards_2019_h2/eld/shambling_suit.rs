// Generated from the card store by `just card header`: notes go below the end marker.
//! Shambling Suit {3}
//! Artifact Creature — Construct, */3
//!
//! Shambling Suit's power is equal to the number of artifacts and/or enchantments you control.
// End of the generated card header.
// Provisional (unread c3222db04e09, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShamblingSuit
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: None,
        modifications: &[power_is(&Amount::Count(&permanents(Filter::AnyOf(&[
            Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
            Filter::All(&[
                Filter::Types(Types::ENCHANTMENT),
                Filter::Whose(&Players::You),
            ]),
        ]))))],
    })])
    .card();
