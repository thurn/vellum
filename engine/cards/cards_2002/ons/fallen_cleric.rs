// Generated from the card store by `just card header`: notes go below the end marker.
//! Fallen Cleric {4}{B}
//! Creature — Zombie Cleric, 4/2
//!
//! Protection from Clerics
//! Morph {4}{B} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Phase draft 6bb21feceedf: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FallenCleric
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            SourceClass::Subtype(Subtype::Cleric),
        ))],
    })])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{4}{B}")))])
    .card();
