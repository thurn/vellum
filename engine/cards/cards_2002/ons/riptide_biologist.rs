// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Biologist {1}{U}
//! Creature — Human Wizard, 1/2
//!
//! Protection from Beasts
//! Morph {2}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread f8a9dc68518b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiptideBiologist
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: this(),
        condition: None,
        modifications: &[Modification::AddProtection(Protection::From(
            SourceClass::Subtype(Subtype::Beast),
        ))],
    })])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{2}{U}")))])
    .card();
