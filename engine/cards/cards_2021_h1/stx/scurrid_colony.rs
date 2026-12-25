// Generated from the card store by `just card header`: notes go below the end marker.
//! Scurrid Colony {1}{G}
//! Creature — Squirrel, 2/2
//!
//! Reach
//! This creature gets +2/+2 as long as you control eight or more lands.
// End of the generated card header.
// Provisional (unread 7300d7c5cdee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScurridColony
    .keywords(Keywords::REACH)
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
        modifications: &[Modification::ModifyPt(2, 2)],
    })])
    .card();
