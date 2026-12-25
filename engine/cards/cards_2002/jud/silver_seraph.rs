// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Seraph {5}{W}{W}{W}
//! Creature — Angel, 6/6
//!
//! Flying
//! Threshold — Other creatures you control get +2/+2 as long as there are seven or more cards in
//! your graveyard.
// End of the generated card header.
// Provisional (unread 2ad866d7ef65, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SilverSeraph
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Other(&permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ]))),
        condition: Some(Condition::Compare(
            Amount::Count(&graveyard_of(&Players::You)),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();
