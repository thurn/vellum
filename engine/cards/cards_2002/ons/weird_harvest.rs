// Generated from the card store by `just card header`: notes go below the end marker.
//! Weird Harvest {X}{G}{G}
//! Sorcery
//!
//! Each player may search their library for up to X creature cards, reveal those cards, put them
//! into their hand, then shuffle.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WeirdHarvest
    .abilities(&[Ability::spell().effect(&for_each_player(
        each_player(),
        &may(
            that_player(),
            &Effect::Search {
                player: that_player(),
                filter: Filter::Types(Types::CREATURE),
                count: Amount::X,
                found: Found::RevealToHand,
            },
        ),
    ))])
    .card();
