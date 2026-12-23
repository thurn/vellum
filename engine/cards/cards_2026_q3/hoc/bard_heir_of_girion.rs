// Generated from the card store by `just card header`: notes go below the end marker.
//! Bard, Heir of Girion {2}{W}{U}
//! Legendary Creature — Human Archer, 4/4
//!
//! Reach, vigilance
//! Other creatures you control get +1/+1.
//! Whenever you attack, draw a card.
// End of the generated card header.
// Phase draft 1acb7423e36c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BardHeirOfGirion
    .keywords(Keywords::REACH.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&draw(you(), 1)),
    ])
    .card();
