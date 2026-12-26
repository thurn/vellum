// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistmeadow Skulk {1}{W}
//! Creature — Kithkin Rogue, 1/1
//!
//! Lifelink, protection from mana value 3 or greater
// End of the generated card header.
// Provisional (unread 1316a19267d1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MistmeadowSkulk
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &mana_value_at_least(3),
        ))],
    })])
    .card();
