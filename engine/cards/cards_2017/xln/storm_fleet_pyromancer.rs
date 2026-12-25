// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Fleet Pyromancer {4}{R}
//! Creature — Human Pirate Wizard, 3/2
//!
//! Raid — When this creature enters, if you attacked this turn, this creature deals 2 damage to any
//! target.
// End of the generated card header.
// Provisional (unread f289bd3418c0, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormFleetPyromancer
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .card();
