// Generated from the card store by `just card header`: notes go below the end marker.
//! Brotherhood Ambushers {4}{B}
//! Creature — Human Assassin, 6/3
//!
//! Freerunning {3}{B} (You may cast this spell for its freerunning cost if you dealt combat damage
//! to a player this turn with an Assassin or commander.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrotherhoodAmbushers
    .casting(&[CastingOption::keyed(
        CostKeyword::Freerunning,
        mana("{3}{B}"),
    )])
    .card();
