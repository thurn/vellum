// Generated from the card store by `just card header`: notes go below the end marker.
//! Psychic Spiral {4}{U}
//! Instant
//!
//! Shuffle all cards from your graveyard into your library. Target player mills that many cards.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PsychicSpiral
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            shuffle_into(you(), graveyard_of(&Players::You)),
            Effect::Mill {
                player: target_player(),
                count: Amount::ThatMany,
            },
        ]))])
    .card();
