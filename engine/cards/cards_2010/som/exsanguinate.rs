// Generated from the card store by `just card header`: notes go below the end marker.
//! Exsanguinate {X}{B}{B}
//! Sorcery
//!
//! Each opponent loses X life. You gain life equal to the life lost this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Exsanguinate
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::LoseLife {
            player: Players::EachOpponent,
            amount: Amount::X,
        },
        Effect::GainLife {
            player: you(),
            amount: Amount::ThatMany,
        },
    ]))])
    .card();
