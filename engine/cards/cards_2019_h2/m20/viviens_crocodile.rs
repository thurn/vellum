// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien's Crocodile {2}{G}
//! Creature — Crocodile Spirit, 3/3
//!
//! This creature gets +1/+1 as long as you control a Vivien planeswalker.
// End of the generated card header.
// Provisional (unread 9008aaa25e93, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ViviensCrocodile
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Vivien),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(1, 1)],
    })])
    .card();
