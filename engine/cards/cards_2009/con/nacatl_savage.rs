// Generated from the card store by `just card header`: notes go below the end marker.
//! Nacatl Savage {1}{G}
//! Creature — Cat Warrior, 2/1
//!
//! Protection from artifacts
// End of the generated card header.
// Provisional (unread 7798c9682f2f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NacatlSavage
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Types(Types::ARTIFACT),
        ))],
    })])
    .card();
