// Generated from the card store by `just card header`: notes go below the end marker.
//! Firecannon Blast {1}{R}{R}
//! Sorcery
//!
//! Firecannon Blast deals 3 damage to target creature.
//! Raid — Firecannon Blast deals 6 damage instead if you attacked this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirecannonBlast
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&if_else(
            Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(6),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .flavor_words(&[FlavorWord::instead_last(0, "Raid")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
