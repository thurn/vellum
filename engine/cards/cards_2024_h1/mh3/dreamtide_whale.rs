// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreamtide Whale {2}{U}
//! Creature — Whale, 7/5
//!
//! Vanishing 2 (This creature enters with two time counters on it. At the beginning of your upkeep,
//! remove a time counter from it. When the last is removed, sacrifice it.)
//! Whenever a player casts their second spell each turn, proliferate. (Choose any number of
//! permanents and/or players, then give each another counter of each kind already there.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DreamtideWhale
    .abilities(&[
        Ability::vanishing(2),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
        Ability::triggered(
            &Trigger::casts(each_player(), Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&Effect::Proliferate),
    ])
    .card();
