// Generated from the card store by `just card header`: notes go below the end marker.
//! Rowan's Battleguard {3}{R}
//! Creature — Human Knight, 3/3
//!
//! First strike
//! As long as you control a Rowan planeswalker, this creature gets +3/+0.
// End of the generated card header.
// Provisional (unread 001df64a046e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RowansBattleguard
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Rowan),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::ModifyPt(3, 0)],
    })])
    .card();
