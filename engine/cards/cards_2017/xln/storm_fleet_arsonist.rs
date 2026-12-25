// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm Fleet Arsonist {4}{R}
//! Creature — Orc Pirate, 4/4
//!
//! Raid — When this creature enters, if you attacked this turn, target opponent sacrifices a
//! permanent of their choice.
// End of the generated card header.
// Provisional (unread 0706d4e55a2b, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormFleetArsonist
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .target(&TargetSpec::opponent())
        .effect(&sacrifice_chosen(target_player(), Filter::Any, 1))])
    .card();
