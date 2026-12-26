// Generated from the card store by `just card header`: notes go below the end marker.
//! Swamp Mosquito {1}{B}
//! Creature — Insect, 0/1
//!
//! Flying
//! Whenever this creature attacks and isn't blocked, defending player gets a poison counter. (A
//! player with ten or more poison counters loses the game.)
// End of the generated card header.
// Provisional (unread f28e63c49dfc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwampMosquito
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&add_player_counters(
            defending_player(),
            CounterKind::Poison,
            1,
        )),
    ])
    .card();
