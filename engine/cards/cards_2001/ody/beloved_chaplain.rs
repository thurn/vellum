// Generated from the card store by `just card header`: notes go below the end marker.
//! Beloved Chaplain {1}{W}
//! Creature — Human Cleric, 1/1
//!
//! Protection from creatures
// End of the generated card header.
// Phase draft fa5b278e6676: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BelovedChaplain
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            SourceClass::Creatures,
        ))],
    })])
    .card();
