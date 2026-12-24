// Generated from the card store by `just card header`: notes go below the end marker.
//! Uktabi Efreet {2}{G}{G}
//! Creature — Efreet, 5/4
//!
//! Cumulative upkeep {G} (At the beginning of your upkeep, put an age counter on this permanent,
//! then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// End of the generated card header.
// Provisional (unread 7d6085108196, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UktabiEfreet
    .abilities(&[Ability::cumulative_upkeep(Cost::mana(mana("{G}")))])
    .card();
