// Generated from the card store by `just card header`: notes go below the end marker.
//! Charmed Clothier {4}{W}
//! Creature — Faerie Advisor, 3/3
//!
//! Flying
//! When this creature enters, create a Royal Role token attached to another target creature you
//! control. (If you control another Role on it, put that one into the graveyard. Enchanted creature
//! gets +1/+1 and has ward {1}.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{ROYAL_ROLE, create_role};

static ABILITIES: &[Ability] = &[Ability::triggered(&Trigger::ENTERS)
    .target(&TargetSpec::permanent(creature_you_control()).other())
    .effect(&Effect::Keyword(&create_role(&ROYAL_ROLE, target())))];

pub static CARD: CardDef = Printed::CharmedClothier
    .keywords(Keywords::FLYING)
    .abilities(ABILITIES)
    .card()
    .creating(&[&ROYAL_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
