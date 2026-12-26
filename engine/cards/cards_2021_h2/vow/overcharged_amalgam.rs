// Generated from the card store by `just card header`: notes go below the end marker.
//! Overcharged Amalgam {2}{U}{U}
//! Creature — Zombie Horror, 3/3
//!
//! Flash
//! Flying
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, counter target spell, activated ability, or triggered
//! ability.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::OverchargedAmalgam
    .keywords(Keywords::FLASH.union(Keywords::FLYING))
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(&const { Trigger::of(TriggerEvent::Exploits, Subject::This) })
            .target(&TargetSpec::spell_or_ability())
            .effect(&counter(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
