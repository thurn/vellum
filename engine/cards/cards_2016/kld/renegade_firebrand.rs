// Generated from the card store by `just card header`: notes go below the end marker.
//! Renegade Firebrand {2}{R}
//! Creature — Human Warrior, 3/2
//!
//! As long as you control a Chandra planeswalker, this creature gets +1/+0 and has first strike.
//! (It deals combat damage before creatures without first strike.)
// End of the generated card header.
// Provisional (unread 27c3dfb12bb7, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenegadeFirebrand
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Chandra),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[
            Modification::ModifyPt(1, 0),
            Modification::AddKeywords(Keywords::FIRST_STRIKE),
        ],
    })])
    .card();
