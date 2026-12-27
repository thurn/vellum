// Generated from the card store by `just card header`: notes go below the end marker.
//! Jarad's Orders {2}{B}{G}
//! Sorcery
//!
//! Search your library for up to two creature cards and reveal them. Put one into your hand and the
//! other into your graveyard. Then shuffle.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JaradsOrders
    .abilities(&[Ability::spell().effect(&Effect::Search {
        player: Players::You,
        filter: Filter::Types(Types::CREATURE),
        count: Amount::Fixed(2),
        found: Found::Split {
            first: PutTo::Hand { reveal: true },
            rest: PutTo::Graveyard,
        },
    })])
    .wordings(&[Wording::of(0).joined(&[Join::And, Join::Stop])])
    .card();
