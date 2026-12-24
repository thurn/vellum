// Generated from the card store by `just card header`: notes go below the end marker.
//! Celestial Messenger {2}{U}{U}
//! Creature — Bird Spirit, 3/2
//!
//! Flash (You may cast this card any time you could cast an instant.)
//! Flying
//! This creature gets +1/+1 as long as you control a Yanling planeswalker.
// End of the generated card header.
// Provisional (unread 347ee7c94e5e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CelestialMessenger
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Subtype(Subtype::Yanling),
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
