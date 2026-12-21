// Generated from the card store by `just card header`: notes go below the end marker.
//! Agonizing Syphon {3}{B}
//! Sorcery
//!
//! Agonizing Syphon deals 3 damage to any target and you gain 3 life.
// End of the generated card header.
// Phase draft 286fc42272fc: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AgonizingSyphon
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            gain_life(you(), 3),
        ]))])
    .card();
