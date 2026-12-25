// Generated from the card store by `just card header`: notes go below the end marker.
//! Splashy Spellcaster {3}{U}
//! Creature — Elemental Wizard, 2/4
//!
//! Whenever you cast an instant or sorcery spell, create a Sorcerer Role token attached to up to
//! one other target creature you control. (If you control another Role on it, put that one into the
//! graveyard. Enchanted creature gets +1/+1 and has "Whenever this creature attacks, scry 1.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{SORCERER_ROLE, create_role};

pub static CARD: CardDef = Printed::SplashySpellcaster
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .target(&TargetSpec::up_to_one(TargetKind::Permanent, creature_you_control()).other())
            .effect(&Effect::Keyword(&create_role(&SORCERER_ROLE, target()))),
    ])
    .card()
    .creating(&[&SORCERER_ROLE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
