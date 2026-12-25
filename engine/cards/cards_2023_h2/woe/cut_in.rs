// Generated from the card store by `just card header`: notes go below the end marker.
//! Cut In {3}{R}
//! Sorcery
//!
//! Cut In deals 4 damage to target creature.
//! Create a Young Hero Role token attached to up to one target creature you control. (If you
//! control another Role on it, put that one into the graveyard. Enchanted creature has "Whenever
//! this creature attacks, if its toughness is 3 or less, put a +1/+1 counter on it.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{YOUNG_HERO_ROLE, create_role};

pub static CARD: CardDef = Printed::CutIn
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()),
        ])
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(4),
            },
            Effect::Keyword(&create_role(&YOUNG_HERO_ROLE, nth_target(1))),
        ]))])
    .card()
    .creating(&[&YOUNG_HERO_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
