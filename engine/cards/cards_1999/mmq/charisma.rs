// Generated from the card store by `just card header`: notes go below the end marker.
//! Charisma {U}{U}{U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals damage to a creature, gain control of the other creature for
//! as long as this Aura remains on the battlefield.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::Charisma
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Any,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&modify(
            that_card(),
            &[Modification::Control],
            Duration::WhileSource(SourceBound::REMAINS),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
