// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Sentinel {5}
//! Artifact Creature — Golem, 2/6
//!
//! As long as you control a Teferi planeswalker, this creature gets +4/+0.
// End of the generated card header.
// Provisional (unread 5d2f92aba05c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisSentinel
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Teferi),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(4, 0)],
    })])
    .card();
