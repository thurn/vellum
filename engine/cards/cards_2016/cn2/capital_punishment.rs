// Generated from the card store by `just card header`: notes go below the end marker.
//! Capital Punishment {4}{B}{B}
//! Sorcery
//!
//! Council's dilemma — Starting with you, each player votes for death or taxes. Each opponent
//! sacrifices a creature of their choice for each death vote and discards a card for each taxes
//! vote.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CapitalPunishment
    .abilities(&[Ability::spell().effect(&Effect::vote(
        &["death", "taxes"],
        &sequence(&[
            Effect::SacrificeChosen {
                player: each_opponent(),
                filter: creature(),
                count: Amount::Votes(0),
                distinct_types: Types::NONE,
                other: false,
            },
            Effect::Discard {
                player: each_opponent(),
                count: Amount::Votes(1),
            },
        ]),
    ))])
    .card();
