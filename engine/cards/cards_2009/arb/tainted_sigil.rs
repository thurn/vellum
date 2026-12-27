// Generated from the card store by `just card header`: notes go below the end marker.
//! Tainted Sigil {1}{W}{B}
//! Artifact
//!
//! {T}, Sacrifice this artifact: You gain life equal to the total life lost by all players this
//! turn. (Damage causes loss of life.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TaintedSigil
    .abilities(&[
        Ability::activated(tap_and_sacrifice()).effect(&Effect::GainLife {
            player: you(),
            amount: Amount::Tally(Players::EachPlayer, Tally::LifeLost, Span::ThisTurn),
        }),
    ])
    .card();
