// Generated from the card store by `just card header`: notes go below the end marker.
//! Fireforger's Puzzleknot {2}
//! Artifact
//!
//! When this artifact enters, it deals 1 damage to any target.
//! {2}{R}, Sacrifice this artifact: It deals 1 damage to any target.
// End of the generated card header.
// Phase draft eb822fbd89e8: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FireforgersPuzzleknot
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(1)),
    ])
    .card();
