// Generated from the card store by `just card header`: notes go below the end marker.
//! Seizan, Perverter of Truth {3}{B}{B}
//! Legendary Creature — Demon Spirit, 6/5
//!
//! At the beginning of each player's upkeep, that player loses 2 life and draws two cards.
// End of the generated card header.
// Provisional (unread 8341c3df17ea, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SeizanPerverterOfTruth
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sequence(&[lose_life(that_player(), 2), draw(that_player(), 2)]),
        ),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
