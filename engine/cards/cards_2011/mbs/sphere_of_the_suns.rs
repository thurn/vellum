// Generated from the card store by `just card header`: notes go below the end marker.
//! Sphere of the Suns {2}
//! Artifact
//!
//! This artifact enters tapped and with three charge counters on it.
//! {T}, Remove a charge counter from this artifact: Add one mana of any color.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SphereOfTheSuns
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Charge,
            &Amount::Fixed(3),
        ))
        .in_paragraph_before(),
        Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove(CounterKind::Charge)]),
            ManaSet::any_color(1),
        ),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
