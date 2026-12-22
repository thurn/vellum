// Generated from the card store by `just card header`: notes go below the end marker.
//! Furious Assault {2}{R}
//! Enchantment
//!
//! Whenever you cast a creature spell, this enchantment deals 1 damage to target player or
//! planeswalker.
// End of the generated card header.
// Phase draft 5b37de28eb8e: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuriousAssault
    .abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        Filter::Types(Types::CREATURE),
    ))
    .target(&TargetSpec::one(
        TargetKind::PermanentOrPlayer,
        Filter::Types(Types::PLANESWALKER),
    ))
    .effect(&deal_damage_to_any_target(1))])
    .card();
