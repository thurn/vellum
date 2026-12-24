// Generated from the card store by `just card header`: notes go below the end marker.
//! Nacatl Savage {1}{G}
//! Creature — Cat Warrior, 2/1
//!
//! Protection from artifacts
// End of the generated card header.
// Provisional (unread 8b7c610cc911, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NacatlSavage
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            SourceClass::Artifacts,
        ))],
    })])
    .card();
