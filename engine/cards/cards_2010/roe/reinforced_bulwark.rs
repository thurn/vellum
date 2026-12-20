// Generated from the card store by `just card header`: notes go below the end marker.
//! Reinforced Bulwark {3}
//! Artifact Creature — Wall, 0/4
//!
//! Defender
//! {T}: Prevent the next 1 damage that would be dealt to you this turn.
// End of the generated card header.
// Phase draft 9effe911fb67: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReinforcedBulwark
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&prevent_next_damage(Recipients::Players(you()), 1))
    ])
    .card();
