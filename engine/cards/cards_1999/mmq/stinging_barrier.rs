// Generated from the card store by `just card header`: notes go below the end marker.
//! Stinging Barrier {2}{U}{U}
//! Creature — Wall, 0/4
//!
//! Defender (This creature can't attack.)
//! {U}, {T}: This creature deals 1 damage to any target.
// End of the generated card header.
// Phase draft f5cc153c2a58: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StingingBarrier
    .keywords(Keywords::DEFENDER)
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1))],
    )
    .card();
