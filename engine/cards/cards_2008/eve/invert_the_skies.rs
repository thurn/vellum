// Generated from the card store by `just card header`: notes go below the end marker.
//! Invert the Skies {3}{G/U}
//! Instant
//!
//! Creatures your opponents control lose flying until end of turn if {G} was spent to cast this
//! spell, and creatures you control gain flying until end of turn if {U} was spent to cast this
//! spell. (Do both if {G}{U} was spent.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::InvertTheSkies
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(
            Condition::SpentMana(mana("{G}")),
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                &[Modification::LoseKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ),
        if_then(
            Condition::SpentMana(mana("{U}")),
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::AddKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ),
    ]))])
    .wordings(&[Wording::of(0).says_condition_last().joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
