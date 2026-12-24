// Generated from the card store by `just card header`: notes go below the end marker.
//! Vial Smasher, Gleeful Grenadier {B}{R}
//! Legendary Creature — Goblin Mercenary, 3/2
//!
//! Whenever another outlaw you control enters, Vial Smasher deals 1 damage to target opponent.
//! (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

const ANOTHER_OUTLAW_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::Another(Filter::All(&[Filter::OUTLAW, yours()])),
);

pub static CARD: CardDef = Printed::VialSmasherGleefulGrenadier
    .abilities(&[Ability::triggered(&ANOTHER_OUTLAW_ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&deal_damage_to(target_player(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
