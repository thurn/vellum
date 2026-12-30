// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Fleet Negotiator {2}{U}
//! Creature — Siren Pirate, 2/2
//!
//! Flying
//! Parley — Whenever this creature attacks, each player reveals the top card of their library. For
//! each nonland card revealed this way, you create a Map token. Then each player draws a card. (A
//! Map token is an artifact with "{1}, {T}, Sacrifice this token: Target creature you control
//! explores. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MAP;

pub static CARD: CardDef = Printed::StormFleetNegotiator
    .keywords(Keywords::FLYING)
    .abilities(&[whenever_attacks(&sequence(&[
        reveal(top_of_library(&Players::EachPlayer, 1)),
        create_tokens_arriving(you(), &MAP, NONLAND_REVEALED_COUNT, Arrival::NONE),
        draw(each_player(), 1),
    ]))])
    .flavor_words(&[FlavorWord::new(0, "Parley")])
    .card()
    .creating(&[&MAP]);
