// Generated from the card store by `just card header`: notes go below the end marker.
//! Foothill Guide {W}
//! Creature — Human Cleric, 1/1
//!
//! Protection from Goblins
//! Morph {W} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any time
//! for its morph cost.)
// End of the generated card header.
// Phase draft b2cf7b4e735a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FoothillGuide
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            SourceClass::Subtype(Subtype::Goblin),
        ))],
    })])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{W}")))])
    .card();
