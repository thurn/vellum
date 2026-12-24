// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorehorn Raider {4}{R}
//! Creature — Minotaur Pirate, 4/4
//!
//! Raid — When this creature enters, if you attacked this turn, this creature deals 2 damage to any
//! target.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorehornRaider
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::AttackedThisTurn(you()))
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(2))])
    .flavor_words(&[FlavorWord::new(0, "Raid")])
    .card();

