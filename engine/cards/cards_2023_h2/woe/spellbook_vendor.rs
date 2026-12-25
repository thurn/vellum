// Generated from the card store by `just card header`: notes go below the end marker.
//! Spellbook Vendor {1}{W}
//! Creature — Human Peasant, 2/2
//!
//! Vigilance
//! At the beginning of combat on your turn, you may pay {1}. When you do, create a Sorcerer Role
//! token attached to target creature you control. (If you control another Role on it, put that one
//! into the graveyard. Enchanted creature gets +1/+1 and has "Whenever this creature attacks, scry
//! 1.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{SORCERER_ROLE, create_role};

pub static CARD: CardDef = Printed::SpellbookVendor
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[may_pay(you(), mana("{1}")), reflexive(Condition::Did, 1)]),
        ),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&Effect::Keyword(&create_role(&SORCERER_ROLE, target()))),
    ])
    .card()
    .creating(&[&SORCERER_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
