// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun Quan, Lord of Wu {4}{U}{U}
//! Legendary Creature — Human Soldier, 4/4
//!
//! Creatures you control have horsemanship. (They can't be blocked except by creatures with
//! horsemanship.)
// End of the generated card header.
// Phase draft d7afefabac04: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunQuanLordOfWu
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
        ])),
        condition: None,
        modifications: &[Modification::AddKeywords(Keywords::HORSEMANSHIP)],
    })])
    .card();
