// Generated from the card store by `just card header`: notes go below the end marker.
//! Rusting Golem {4}
//! Artifact Creature — Golem, */*
//!
//! Fading 5 (This creature enters with five fade counters on it. At the beginning of your upkeep,
//! remove a fade counter from it. If you can't, sacrifice it.)
//! Rusting Golem's power and toughness are each equal to the number of fade counters on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RustingGolem
    .abilities(&[
        Ability::fading(5),
        Ability::fading_upkeep(),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Counters(Objects::This, CounterKind::Fade),
                &Amount::Counters(Objects::This, CounterKind::Fade),
            )],
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
