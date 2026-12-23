// Generated from the card store by `just card header`: notes go below the end marker.
//! Cornered Crook {4}{R}
//! Creature — Lizard Warrior, 5/4
//!
//! When this creature enters, you may sacrifice an artifact. When you do, this creature deals 3
//! damage to any target.
// End of the generated card header.
// Phase draft 4952ee083373: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorneredCrook
    .abilities(&[
        when_enters(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(3)),
    ])
    .card();
