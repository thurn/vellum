// Generated from the card store by `just card header`: notes go below the end marker.
//! Final Punishment {3}{B}{B}
//! Sorcery
//!
//! Target player loses life equal to the damage already dealt to that player this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FinalPunishment
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&Effect::LoseLife {
            player: target_player(),
            amount: Amount::Tally(target_player(), Tally::DamageTaken, Span::ThisTurn),
        })])
    .card();
