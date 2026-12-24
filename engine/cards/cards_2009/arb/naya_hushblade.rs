// Generated from the card store by `just card header`: notes go below the end marker.
//! Naya Hushblade {R/W}{G}
//! Creature — Elf Rogue, 2/1
//!
//! As long as you control another multicolored permanent, this creature gets +1/+1 and has shroud.
//! (It can't be the target of spells or abilities.)
// End of the generated card header.
// Provisional (unread b9b4cfb79c70, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NayaHushblade
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::Other(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Multicolored,
                ]),
            })),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 1),
            Modification::AddKeywords(Keywords::SHROUD),
        ],
    })])
    .card();
