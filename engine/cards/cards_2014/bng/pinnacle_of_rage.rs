// Generated from the card store by `just card header`: notes go below the end marker.
//! Pinnacle of Rage {4}{R}{R}
//! Sorcery
//!
//! Pinnacle of Rage deals 3 damage to each of two targets.
// End of the generated card header.
// Provisional (unread 41fa3faf9a7e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PinnacleOfRage
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target().range(2, 2))
        .effect(&deal_damage_to_any_target(3))])
    .card();
