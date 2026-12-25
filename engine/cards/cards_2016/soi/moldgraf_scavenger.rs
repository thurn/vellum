// Generated from the card store by `just card header`: notes go below the end marker.
//! Moldgraf Scavenger {1}{G}
//! Creature — Fungus, 0/4
//!
//! Delirium — This creature gets +3/+0 as long as there are four or more card types among cards in
//! your graveyard.
// End of the generated card header.
// Provisional (unread 7c17b1d0ce4c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoldgrafScavenger
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Distinct(Quality::CardType, &graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(4),
        )),
        modifications: &[Modification::ModifyPt(3, 0)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Delirium")])
    .card();
