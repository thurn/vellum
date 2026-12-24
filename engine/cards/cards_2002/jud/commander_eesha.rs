// Generated from the card store by `just card header`: notes go below the end marker.
//! Commander Eesha {2}{W}{W}
//! Legendary Creature — Bird Soldier, 2/4
//!
//! Flying, protection from creatures
// End of the generated card header.
// Phase draft 363617ee5197: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CommanderEesha
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            SourceClass::Creatures,
        ))],
    })])
    .card();
