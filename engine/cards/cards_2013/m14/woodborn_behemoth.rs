// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodborn Behemoth {3}{G}{G}
//! Creature — Elemental, 4/4
//!
//! As long as you control eight or more lands, this creature gets +4/+4 and has trample. (It can
//! deal excess combat damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Phase draft bad6cb0495b0: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodbornBehemoth
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(8),
        )),
        modifications: &[
            Modification::ModifyPt(4, 4),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
