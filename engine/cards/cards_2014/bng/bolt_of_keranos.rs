// Generated from the card store by `just card header`: notes go below the end marker.
//! Bolt of Keranos {1}{R}{R}
//! Sorcery
//!
//! Bolt of Keranos deals 3 damage to any target. Scry 1. (Look at the top card of your library. You
//! may put that card on the bottom.)
// End of the generated card header.
// Phase draft e4afcb3013ef: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoltOfKeranos
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(3), scry(you(), 1)]))])
    .card();
