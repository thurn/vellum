// Generated from the card store by `just card header`: notes go below the end marker.
//! Jund Hackblade {B/G}{R}
//! Creature — Goblin Berserker, 2/1
//!
//! As long as you control another multicolored permanent, this creature gets +1/+1 and has haste.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JundHackblade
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
            Modification::AddKeywords(Keywords::HASTE),
        ],
    })])
    .card();
