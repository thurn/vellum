// Generated from the card store by `just card header`: notes go below the end marker.
//! Raksha Golden Cub {5}{W}{W}
//! Legendary Creature — Cat Soldier, 3/4
//!
//! Vigilance
//! As long as Raksha Golden Cub is equipped, Cat creatures you control get +2/+2 and have double
//! strike.
// End of the generated card header.
// Phase draft 810d07738270: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RakshaGoldenCub
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Cat),
        ])),
        condition: Some(Condition::Is(Objects::This, Filter::Equipped)),
        modifications: &[
            Modification::ModifyPt(2, 2),
            Modification::AddKeywords(Keywords::DOUBLE_STRIKE),
        ],
    })])
    .card();
