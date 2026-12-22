// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Bowman {R}
//! Creature — Human Soldier Archer, 1/1
//!
//! Sacrifice this creature: It deals 1 damage to any target. Activate only during your turn, before
//! attackers are declared.
// End of the generated card header.
// Phase draft 2abb89d164a9: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireBowman
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
        .only_if(&Condition::During {
            turn: Some(Players::You),
            point: TurnPoint::BeforeStep(TurnStep::DeclareAttackers),
        })
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();
