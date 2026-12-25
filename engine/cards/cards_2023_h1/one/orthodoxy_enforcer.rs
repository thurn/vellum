// Generated from the card store by `just card header`: notes go below the end marker.
//! Orthodoxy Enforcer {3}{W}
//! Creature — Phyrexian Cleric, 2/4
//!
//! Vigilance
//! This creature gets +2/+0 as long as you control two or more artifacts.
// End of the generated card header.
// Provisional (unread 8beb971fd0b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OrthodoxyEnforcer
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Whose(&Players::You),
                Filter::InZone(Zone::Battlefield),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(2),
        )),
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
