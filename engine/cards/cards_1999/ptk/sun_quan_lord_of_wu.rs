// Generated from the card store by `just card header`: notes go below the end marker.
//! Sun Quan, Lord of Wu {4}{U}{U}
//! Legendary Creature — Human Soldier, 4/4
//!
//! Creatures you control have horsemanship. (They can't be blocked except by creatures with
//! horsemanship.)
// End of the generated card header.
// Provisional (unread d7afefabac04, rulings, ui): `just set debt` says what is left to settle.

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
