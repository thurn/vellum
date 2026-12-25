// Generated from the card store by `just card header`: notes go below the end marker.
//! Gnarlwood Dryad {G}
//! Creature — Dryad Horror, 1/1
//!
//! Deathtouch
//! Delirium — This creature gets +2/+2 as long as there are four or more card types among cards in
//! your graveyard.
// End of the generated card header.
// Provisional (unread 1d4a426909e8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GnarlwoodDryad
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
