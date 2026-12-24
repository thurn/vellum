// Generated from the card store by `just card header`: notes go below the end marker.
//! Angrath's Ambusher {2}{B}
//! Creature — Orc Pirate, 2/3
//!
//! This creature gets +2/+0 as long as you control an Angrath planeswalker.
// End of the generated card header.
// Provisional (unread 9b0635ca5eb9, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AngrathsAmbusher
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Angrath),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(2, 0)],
    })])
    .card();
