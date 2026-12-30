// Generated from the card store by `just card header`: notes go below the end marker.
//! Regal Sliver {3}{W}
//! Creature — Sliver, 3/3
//!
//! Sliver creatures you control have "When this creature enters, Slivers you control get +1/+1
//! until end of turn if you're the monarch. Otherwise, you become the monarch."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RegalSliver
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Subtype(Subtype::Sliver),
        ])),
        condition: None,
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[when_enters(&if_else(
        Condition::Holds(Players::You, PlayerDesignation::Monarch),
        &modify(
            permanents(Filter::All(&[
                Filter::Subtype(Subtype::Sliver),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
        &become_monarch(you()),
    ))])
    .card()
    .creating(&[&crate::designations::THE_MONARCH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
