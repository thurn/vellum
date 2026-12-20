// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Gyrfalcon {3}{W}
//! Creature — Bird, 3/3
//!
//! Defender, flying
//! Whenever you cast a white spell, this creature loses defender until end of turn.
// End of the generated card header.
// Phase draft 6a6a91d155dd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoyalGyrfalcon
    .keywords(Keywords::DEFENDER.union(Keywords::FLYING))
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::WHITE))).effect(
            &modify(
                this(),
                &[Modification::LoseKeywords(Keywords::DEFENDER)],
                Duration::EndOfTurn,
            ),
        ),
    ])
    .card();
