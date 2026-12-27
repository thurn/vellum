// Generated from the card store by `just card header`: notes go below the end marker.
//! Archangel's Light {7}{W}
//! Sorcery
//!
//! You gain 2 life for each card in your graveyard, then shuffle your graveyard into your library.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArchangelsLight
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::GainLife {
            player: you(),
            amount: Amount::Times(2, &Amount::Count(&graveyard_of(&Players::You))),
        },
        shuffle_into(you(), graveyard_of(&Players::You)),
    ]))])
    .card();
