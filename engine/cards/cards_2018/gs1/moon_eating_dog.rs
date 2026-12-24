// Generated from the card store by `just card header`: notes go below the end marker.
//! Moon-Eating Dog {3}{U}
//! Creature — Dog, 3/3
//!
//! As long as you control a Yanling planeswalker, this creature has flying. (It can't be blocked
//! except by creatures with flying or reach.)
// End of the generated card header.
// Provisional (unread 387480602f87, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MoonEatingDog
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
        modifications: &[Modification::AddKeywords(Keywords::FLYING)],
    })])
    .card();
