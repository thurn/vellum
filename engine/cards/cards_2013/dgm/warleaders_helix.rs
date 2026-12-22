// Generated from the card store by `just card header`: notes go below the end marker.
//! Warleader's Helix {2}{R}{W}
//! Instant
//!
//! Warleader's Helix deals 4 damage to any target and you gain 4 life.
// End of the generated card header.
// Phase draft be92e2910a45: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarleadersHelix
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(4),
            gain_life(you(), 4),
        ]))])
    .card();
