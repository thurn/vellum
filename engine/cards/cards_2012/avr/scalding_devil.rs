// Generated from the card store by `just card header`: notes go below the end marker.
//! Scalding Devil {1}{R}
//! Creature — Devil, 1/1
//!
//! {2}{R}: This creature deals 1 damage to target player or planeswalker.
// End of the generated card header.
// Phase draft 03d12459747a: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScaldingDevil
    .abilities(&[Ability::activated(Cost::mana(mana("{2}{R}")))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(1))])
    .card();
