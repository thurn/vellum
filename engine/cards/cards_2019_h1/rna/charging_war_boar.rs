// Generated from the card store by `just card header`: notes go below the end marker.
//! Charging War Boar {1}{R}{G}
//! Creature — Boar, 3/1
//!
//! Haste (This creature can attack and {T} as soon as it comes under your control.)
//! As long as you control a Domri planeswalker, this creature gets +1/+1 and has trample. (It can
//! deal excess damage to the player or planeswalker it's attacking.)
// End of the generated card header.
// Provisional (unread afa5fb014d68, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChargingWarBoar
    .keywords(Keywords::HASTE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Domri),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::TRAMPLE),
        ],
    })])
    .card();
