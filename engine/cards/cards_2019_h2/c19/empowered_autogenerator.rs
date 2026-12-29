// Generated from the card store by `just card header`: notes go below the end marker.
//! Empowered Autogenerator {4}
//! Artifact
//!
//! This artifact enters tapped.
//! {T}: Put a charge counter on this artifact. Add X mana of any one color, where X is the number
//! of charge counters on this artifact.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ACTIVATE: Effect = sequence(&[
    add_counters(this(), CounterKind::Charge, 1),
    add_mana_of_one_color(you(), Amount::Counters(this(), CounterKind::Charge)),
]);

pub static CARD: CardDef = Printed::EmpoweredAutogenerator
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::mana_effect(Cost::TAP, ManaSet::any_color(1), &ACTIVATE),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
