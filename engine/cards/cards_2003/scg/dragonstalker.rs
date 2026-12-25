// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonstalker {4}{W}
//! Creature — Bird Soldier, 3/3
//!
//! Flying, protection from Dragons
// End of the generated card header.
// Provisional (unread 1531f406756a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dragonstalker
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            &Filter::Subtype(Subtype::Dragon),
        ))],
    })])
    .card();
