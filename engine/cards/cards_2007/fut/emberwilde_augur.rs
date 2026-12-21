// Generated from the card store by `just card header`: notes go below the end marker.
//! Emberwilde Augur {1}{R}
//! Creature — Goblin Shaman, 2/1
//!
//! Sacrifice this creature: It deals 3 damage to target player or planeswalker. Activate only
//! during your upkeep.
// End of the generated card header.
// Phase draft 9d67f95e9e06: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EmberwildeAugur
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::Step(TurnStep::Upkeep),
        })
        .target(&TargetSpec::one(
            TargetKind::PermanentOrPlayer,
            Filter::Types(Types::PLANESWALKER),
        ))
        .effect(&deal_damage_to_any_target(3))])
    .card();
