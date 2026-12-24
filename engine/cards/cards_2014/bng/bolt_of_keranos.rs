// Generated from the card store by `just card header`: notes go below the end marker.
//! Bolt of Keranos {1}{R}{R}
//! Sorcery
//!
//! Bolt of Keranos deals 3 damage to any target. Scry 1. (Look at the top card of your library. You
//! may put that card on the bottom.)
// End of the generated card header.
// Provisional (unread e4afcb3013ef, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BoltOfKeranos
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[deal_damage_to_any_target(3), scry(you(), 1)]))])
    .card();
