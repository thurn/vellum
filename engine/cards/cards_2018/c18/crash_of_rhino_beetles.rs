// Generated from the card store by `just card header`: notes go below the end marker.
//! Crash of Rhino Beetles {4}{G}
//! Creature — Insect, 5/5
//!
//! Trample
//! This creature gets +10/+10 as long as you control ten or more lands.
// End of the generated card header.
// Provisional (unread 86541a6d9f29, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrashOfRhinoBeetles
    .keywords(Keywords::TRAMPLE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(10),
        )),
        modifications: &[Modification::ModifyPt(10, 10)],
    })])
    .card();
