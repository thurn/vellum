// Generated from the card store by `just card header`: notes go below the end marker.
//! Howling Galefang {2}{G}{G}
//! Creature — Beast, 4/4
//!
//! Vigilance
//! This creature has haste as long as you own a card in exile that has an Adventure.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HowlingGalefang
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Exile,
                filter: Filter::All(&[Filter::Owned(&Players::You), Filter::HasAdventure]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::AddKeywords(Keywords::HASTE)],
    })])
    .card();
