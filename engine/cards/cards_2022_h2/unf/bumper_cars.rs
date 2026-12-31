// Generated from the card store by `just card header`: notes go below the end marker.
//! Bumper Cars
//! Artifact — Attraction
//!
//! Visit — Target creature must be blocked this turn if able.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BumperCars
    .abilities(&[visit(&change_rule(
        &RuleChange {
            players: Players::You,
            what: Governed::MustBeBlocked(target()),
            when: When::AsUsual,
        },
        Duration::EndOfTurn,
    ))
    .target(&TargetSpec::creature())])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARS: &str = Card::BumperCars;
    pub const SCENARIOS: &[Scenario] = &[Scenario::new("Bumper Cars makes the target be blocked")
        .battlefield(P0, &[CARS, Prop::GreenCreature])
        .battlefield(P1, &[Prop::ColorlessCreature])
        .visits(P0, 6)
        .actions(&[
            ME.targets(Prop::GreenCreature),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(Prop::GreenCreature),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(20),
        ])];
}
