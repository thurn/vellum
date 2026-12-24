// Generated from the card store by `just card header`: notes go below the end marker.
//! Loyal Gyrfalcon {3}{W}
//! Creature — Bird, 3/3
//!
//! Defender, flying
//! Whenever you cast a white spell, this creature loses defender until end of turn.
// End of the generated card header.
// Provisional (unread 6a6a91d155dd, rulings, ui): `just set debt` says what is left to settle.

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
