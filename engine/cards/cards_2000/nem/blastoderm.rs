// Generated from the card store by `just card header`: notes go below the end marker.
//! Blastoderm {2}{G}{G}
//! Creature — Beast, 5/5
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! Fading 3 (This creature enters with three fade counters on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
// End of the generated card header.
// Provisional (unread 9131ef13eb27, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Blastoderm
    .keywords(Keywords::SHROUD)
    .abilities(&[Ability::fading(3), Ability::fading_upkeep()])
    .card();
