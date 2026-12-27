// Generated from the card store by `just card header`: notes go below the end marker.
//! Backwoods Survivalists {3}{G}
//! Creature — Human Warrior, 4/3
//!
//! Delirium — This creature gets +1/+1 and has trample as long as there are four or more card types
//! among cards in your graveyard.
// End of the generated card header.
// Provisional (unread 89d61c91d819, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BackwoodsSurvivalists
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
