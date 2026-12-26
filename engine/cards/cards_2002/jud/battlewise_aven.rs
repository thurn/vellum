// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlewise Aven {3}{W}
//! Creature — Bird Soldier, 2/2
//!
//! Flying
//! Threshold — As long as there are seven or more cards in your graveyard, this creature gets +1/+1
//! and has first strike.
// End of the generated card header.
// Provisional (unread 9920a660f399, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlewiseAven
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
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
