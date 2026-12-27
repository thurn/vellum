// Generated from the card store by `just card header`: notes go below the end marker.
//! Malfegor {2}{B}{B}{R}{R}
//! Legendary Creature — Demon Dragon, 6/6
//!
//! Flying
//! When Malfegor enters, discard your hand. Each opponent sacrifices a creature of their choice for
//! each card discarded this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Malfegor
    .keywords(Keywords::FLYING)
    .abilities(&[when_enters(&sequence(&[
        Effect::Discard {
            player: you(),
            count: Amount::Count(&hand_of(&Players::You)),
        },
        Effect::SacrificeChosen {
            player: Players::EachOpponent,
            filter: creature(),
            count: Amount::DiscardedThisWayBy(Players::You),
            distinct_types: Types::NONE,
            other: false,
        },
    ]))])
    .card();
