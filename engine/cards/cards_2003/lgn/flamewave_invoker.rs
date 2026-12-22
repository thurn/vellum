// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamewave Invoker {2}{R}
//! Creature — Goblin Mutant, 2/2
//!
//! {7}{R}: This creature deals 5 damage to target player or planeswalker.
// End of the generated card header.
// Phase draft 98eb6d7ed072: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FlamewaveInvoker
    .abilities(&[Ability::activated(Cost::mana(mana("{7}{R}")))
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(5))])
    .card();
