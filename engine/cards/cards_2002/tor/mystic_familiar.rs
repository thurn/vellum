// Generated from the card store by `just card header`: notes go below the end marker.
//! Mystic Familiar {1}{W}
//! Creature — Bird, 1/2
//!
//! Flying
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1
//! and has protection from black.
// End of the generated card header.
// Provisional (unread 550da3793eaa, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MysticFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddProtection(Protection::Colors(Colors::BLACK)),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
