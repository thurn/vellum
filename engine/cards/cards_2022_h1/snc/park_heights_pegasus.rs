// Generated from the card store by `just card header`: notes go below the end marker.
//! Park Heights Pegasus {G}{W}
//! Creature — Pegasus, 2/1
//!
//! Flying, trample
//! Whenever this creature deals combat damage to a player, draw a card if you had two or more
//! creatures enter the battlefield under your control this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ParkHeightsPegasus
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&if_then(
            Condition::Compare(
                Amount::Tally(Players::You, Tally::CreaturesEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(2),
            ),
            &draw(you(), 1),
        )),
    ])
    .card();
