// Generated from the card store by `just card header`: notes go below the end marker.
//! Kessig Dire Swine {4}{G}{G}
//! Creature — Boar Horror, 6/6
//!
//! Delirium — This creature has trample as long as there are four or more card types among cards in
//! your graveyard.
// End of the generated card header.
// Provisional (unread 7f43963dc479, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KessigDireSwine
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        modifications: &[Modification::AddKeywords(Keywords::TRAMPLE)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
