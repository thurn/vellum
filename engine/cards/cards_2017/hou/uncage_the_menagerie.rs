// Generated from the card store by `just card header`: notes go below the end marker.
//! Uncage the Menagerie {X}{G}{G}
//! Sorcery
//!
//! Search your library for up to X creature cards with different names that each have mana value X,
//! reveal them, put them into your hand, then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UncageTheMenagerie
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::stat(Stat::ManaValue, Comparison::Equal, StatValue::X),
        ]),
        count: Amount::X,
        found: Found::DifferentNamesRevealToHand,
    })])
    .card();
