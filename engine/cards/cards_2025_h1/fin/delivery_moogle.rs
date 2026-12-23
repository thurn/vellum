// Generated from the card store by `just card header`: notes go below the end marker.
//! Delivery Moogle {3}{W}
//! Creature — Moogle, 3/2
//!
//! Flying
//! When this creature enters, search your library and/or graveyard for an artifact card with mana
//! value 2 or less, reveal it, and put it into your hand. If you search your library this way,
//! shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DeliveryMoogle
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&Effect::SearchZones {
        searcher: Players::You,
        owner: &Players::You,
        zones: &[Zone::Library, Zone::Graveyard],
        filter: Filter::All(&[
            Filter::Types(Types::ARTIFACT),
            Filter::Stat {
                stat: Stat::ManaValue,
                cmp: Comparison::AtMost,
                value: StatValue::Number(2),
            },
        ]),
        count: Amount::Fixed(1),
        found: Found::RevealToHand,
        either: true,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
