// Generated from the card store by `just card header`: notes go below the end marker.
//! Bitter Feud {4}{R}
//! Enchantment
//!
//! As this enchantment enters, choose two players.
//! If a source controlled by one of the chosen players would deal damage to the other chosen player
//! or a permanent that player controls, that source deals double that damage to that player or
//! permanent instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BitterFeud
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::TwoPlayers)),
        Ability::replacing(&damage_times(&DamageMatch::BETWEEN_CHOSEN_PLAYERS, 2)),
    ])
    .card();
