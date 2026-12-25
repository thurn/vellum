// Generated from the card store by `just card header`: notes go below the end marker.
//! Moorland Drifter {1}{W}
//! Creature — Spirit, 2/2
//!
//! Delirium — This creature has flying as long as there are four or more card types among cards in
//! your graveyard.
// End of the generated card header.
// Provisional (unread b8ff8e4e3793, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoorlandDrifter
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
