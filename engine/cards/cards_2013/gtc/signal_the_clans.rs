// Generated from the card store by `just card header`: notes go below the end marker.
//! Signal the Clans {R}{G}
//! Instant
//!
//! Search your library for three creature cards and reveal them. If you reveal three cards with
//! different names, choose one of them at random and put that card into your hand. Shuffle the rest
//! into your library.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SignalTheClans
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: you(),
        filter: Filter::Types(Types::CREATURE),
        count: Amount::Fixed(3),
        found: Found::RandomDistinctToHand { required: 3 },
    })])
    .card();
