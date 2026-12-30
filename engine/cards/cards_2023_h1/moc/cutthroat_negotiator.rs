// Generated from the card store by `just card header`: notes go below the end marker.
//! Cutthroat Negotiator {2}{U}{R}
//! Creature — Orc Pirate, 4/3
//!
//! Parley — Whenever this creature attacks, each player reveals the top card of their library. For
//! each nonland card revealed this way, you create a tapped Treasure token. Then each player draws
//! a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::CutthroatNegotiator
    .abilities(&[whenever_attacks(&sequence(&[
        reveal(top_of_library(&Players::EachPlayer, 1)),
        create_tokens_arriving(
            you(),
            &TREASURE,
            NONLAND_REVEALED_COUNT,
            Arrival {
                tapped: true,
                ..Arrival::NONE
            },
        ),
        draw(each_player(), 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Parley")])
    .card()
    .creating(&[&TREASURE]);
