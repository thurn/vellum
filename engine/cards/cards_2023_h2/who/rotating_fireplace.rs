// Generated from the card store by `just card header`: notes go below the end marker.
//! Rotating Fireplace {3}
//! Artifact
//!
//! This artifact enters tapped with a time counter on it.
//! {T}: Add an amount of {C} equal to the number of time counters on this artifact.
//! {4}, {T}: Time travel. Activate only as a sorcery. (For each suspended card you own and each
//! permanent you control with a time counter on it, you may add or remove a time counter.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RotatingFireplace
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Time,
            &Amount::Fixed(1),
        ))
        .in_paragraph_before(),
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Counters(Objects::This, CounterKind::Time),
            )],
        ),
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .effect(&time_travel()),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FIREPLACE: &str = Card::RotatingFireplace;

    pub const SCENARIOS: &[Scenario] =
        &[Scenario::new("With no time counter it taps for no mana")
            .battlefield(P0, &[FIREPLACE])
            .actions(&[
                ME.activates(FIREPLACE, 2),
                ME.tapped(FIREPLACE, 1),
                ME.mana(ManaColor::Colorless, 0),
            ])];
}
