// Generated from the card store by `just card header`: notes go below the end marker.
//! Etali, Primal Storm {4}{R}{R}
//! Legendary Creature — Elder Dinosaur, 6/6
//!
//! Whenever Etali attacks, exile the top card of each player's library, then you may cast any
//! number of spells from among those cards without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EtaliPrimalStorm
    .abilities(&[whenever_attacks(&sequence(&[
        exile(top_of_library(&Players::EachPlayer, 1)),
        Effect::MayCast {
            player: you(),
            card: those(),
            terms: &CastTerms::FREE,
            free_below: None,
            copy: false,
            face: CastFace::Up,
            within_x: false,
            any_number: true,
            instead: None,
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
