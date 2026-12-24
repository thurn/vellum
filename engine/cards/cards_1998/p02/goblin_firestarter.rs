// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Firestarter {R}
//! Creature — Goblin, 1/1
//!
//! Sacrifice this creature: It deals 1 damage to any target. Activate only during your turn, before
//! attackers are declared.
// End of the generated card header.
// Provisional (unread 3ba9fe41cf53, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoblinFirestarter
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
