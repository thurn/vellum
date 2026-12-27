// Generated from the card store by `just card header`: notes go below the end marker.
//! Repay in Kind {5}{B}{B}
//! Sorcery
//!
//! Each player's life total becomes the lowest life total among all players.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Players;

pub static CARD: CardDef = Printed::RepayInKind
    .abilities(&[Ability::spell().effect(&set_life(
        each_player(),
        Amount::Fewest(Players::EachPlayer, &Amount::Life(Players::You)),
    ))])
    .card();
