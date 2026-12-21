// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Drain {4}{B}
//! Sorcery
//!
//! Essence Drain deals 3 damage to any target and you gain 3 life.
// End of the generated card header.
// Phase draft 8232e60711a2: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceDrain
    .abilities(&[Ability::spell()
        .target(&TargetSpec::any_target())
        .effect(&sequence(&[
            deal_damage_to_any_target(3),
            gain_life(you(), 3),
        ]))])
    .card();
