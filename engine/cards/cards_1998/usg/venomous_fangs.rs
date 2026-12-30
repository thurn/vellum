// Generated from the card store by `just card header`: notes go below the end marker.
//! Venomous Fangs {2}{G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Whenever enchanted creature deals damage to a creature, destroy the other creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::VenomousFangs
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Any,
            DealtTo::Permanent(&creature()),
        ))
        .effect(&destroy(that_card())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
