// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Helix {R}{W}
//! Instant
//!
//! Lightning Helix deals 3 damage to any target and you gain 3 life.
// End of the generated card header.
// Phase draft bdffb634eeeb: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LightningHelix
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            gain_life(you(), 3),
        ]))])
    .card();
