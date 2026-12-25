// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodborn Behemoth {3}{G}{G}
//! Creature — Elemental, 4/4
//!
//! As long as you control eight or more lands, this creature gets +4/+4 and has trample. (It can
//! deal excess combat damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread 16793da74068, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodbornBehemoth
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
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
