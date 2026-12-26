// Generated from the card store by `just card header`: notes go below the end marker.
//! Thoughts of Ruin {2}{R}{R}
//! Sorcery
//!
//! Each player sacrifices a land of their choice for each card in your hand.
// End of the generated card header.
// Provisional (unread d933b85b5eb5, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThoughtsOfRuin
    .abilities(&[Ability::spell().effect(&Effect::SacrificeChosen {
        player: each_player(),
        filter: Filter::Types(Types::LAND),
        count: Amount::Count(&cards_in(Zone::Hand, &Players::You, Filter::Any)),
        distinct_types: Types::NONE,
        other: false,
    })])
    .card();
