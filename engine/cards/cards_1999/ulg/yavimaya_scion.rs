// Generated from the card store by `just card header`: notes go below the end marker.
//! Yavimaya Scion {4}{G}
//! Creature — Treefolk, 4/4
//!
//! Protection from artifacts
// End of the generated card header.
// Provisional (unread e0d1cce89f0a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YavimayaScion
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Types(Types::ARTIFACT),
        ))],
    })])
    .card();
