// Generated from the card store by `just card header`: notes go below the end marker.
//! Calciderm {2}{W}{W}
//! Creature — Beast, 5/5
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! Vanishing 4 (This creature enters with four time counters on it. At the beginning of your
//! upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// End of the generated card header.
// Provisional (unread a9e59f67b0e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Calciderm
    .keywords(Keywords::SHROUD)
    .abilities(&[
        Ability::vanishing(4),
        Ability::vanishing_upkeep(),
        Ability::vanishing_sacrifice(),
    ])
    .card();
