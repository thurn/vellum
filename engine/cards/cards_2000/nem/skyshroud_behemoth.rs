// Generated from the card store by `just card header`: notes go below the end marker.
//! Skyshroud Behemoth {5}{G}{G}
//! Creature — Beast, 10/10
//!
//! Fading 2 (This creature enters with two fade counters on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
//! This creature enters tapped.
// End of the generated card header.
// Provisional (unread 6f61c1c312f9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkyshroudBehemoth
    .abilities(&[
        Ability::fading(2),
        Ability::fading_upkeep(),
        Ability::replacing(&Replacement::ENTERS_TAPPED),
    ])
    .card();
