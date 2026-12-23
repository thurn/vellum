// Generated from the card store by `just card header`: notes go below the end marker.
//! Void Helix {4}{B}{B}
//! Instant
//!
//! Void Helix deals 5 damage to any target and you gain 5 life.
// End of the generated card header.
// Phase draft ea6dd2f1d4ad: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoidHelix
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(5),
            gain_life(you(), 5),
        ]))])
    .card();
