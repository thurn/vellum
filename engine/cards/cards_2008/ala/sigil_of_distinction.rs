// Generated from the card store by `just card header`: notes go below the end marker.
//! Sigil of Distinction {X}
//! Artifact — Equipment
//!
//! This Equipment enters with X charge counters on it.
//! Equipped creature gets +1/+1 for each charge counter on this Equipment.
//! Equip—Remove a charge counter from this Equipment.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SigilOfDistinction
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::X,
        )),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Counters(Objects::This, CounterKind::Charge),
                &Amount::Counters(Objects::This, CounterKind::Charge),
                PtSigns::Plus,
            )],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::remove(CounterKind::Charge)]))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&attach(this(), target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
