// Generated from the card store by `just card header`: notes go below the end marker.
//! Suq'Ata Assassin {1}{B}{B}
//! Creature — Human Assassin, 1/1
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Whenever this creature attacks and isn't blocked, defending player gets a poison counter. (A
//! player with ten or more poison counters loses the game.)
// End of the generated card header.
// Provisional (unread 02fce2dd6aee, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SuqataAssassin
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&add_player_counters(
            defending_player(),
            CounterKind::Poison,
            1,
        )),
    ])
    .card();
