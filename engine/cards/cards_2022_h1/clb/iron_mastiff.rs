// Generated from the card store by `just card header`: notes go below the end marker.
//! Iron Mastiff {4}
//! Artifact Creature — Dog, 4/4
//!
//! Whenever this creature attacks, roll a d20 for each player being attacked and ignore all but the
//! highest roll.
//! 1—9 | This creature deals damage equal to its power to you.
//! 10—19 | This creature deals damage equal to its power to defending player.
//! 20 | This creature deals damage equal to its power to each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::phrases::PLAYERS_BEING_ATTACKED;

/// "This creature deals damage equal to its power to [players]."
const fn bites(players: Players) -> Effect {
    Effect::DealDamage {
        to: Recipients::Players(players),
        amount: Amount::Power(this()),
    }
}

pub static CARD: CardDef = Printed::IronMastiff
    .abilities(&[whenever_attacks(&Effect::roll_highest(
        PLAYERS_BEING_ATTACKED,
        20,
        &[Effect::result_table(&[
            row(1, 9, &[bites(Players::You)]),
            row(10, 19, &[bites(Players::DefendingPlayer)]),
            row(20, 20, &[bites(Players::EachOpponent)]),
        ])],
    ))])
    .card();
