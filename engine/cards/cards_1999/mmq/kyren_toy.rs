// Generated from the card store by `just card header`: notes go below the end marker.
//! Kyren Toy {3}
//! Artifact
//!
//! {1}, {T}: Put a charge counter on this artifact.
//! {T}, Remove X charge counters from this artifact: Add an amount of {C} equal to X plus one.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KyrenToy
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP])).effect(&add_counters(
            this(),
            CounterKind::Charge,
            1,
        )),
        Ability::mana_of(
            Cost::of_parts(&[CostPart::TAP, CostPart::remove_x(CounterKind::Charge)]),
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Plus(1, &Amount::X),
            )],
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TOY: &str = Card::KyrenToy;

    pub const SCENARIOS: &[Scenario] = &[
        // X may be 0 (see CR 107.3).
        Scenario::new("Kyren Toy with no counters makes one colorless mana")
            .battlefield(P0, &[TOY])
            .actions(&[ME.activates(TOY, 1), ME.mana(ManaColor::Colorless, 1)]),
    ];
}
