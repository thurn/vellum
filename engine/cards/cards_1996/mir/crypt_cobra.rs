// Generated from the card store by `just card header`: notes go below the end marker.
//! Crypt Cobra {3}{B}
//! Creature — Snake, 3/3
//!
//! Whenever this creature attacks and isn't blocked, defending player gets a poison counter. (A
//! player with ten or more poison counters loses the game.)
// End of the generated card header.
// Provisional (unread c73baf090678, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CryptCobra
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS_AND_ISNT_BLOCKED).effect(&add_player_counters(
            defending_player(),
            CounterKind::Poison,
            1,
        )),
    ])
    .card();
