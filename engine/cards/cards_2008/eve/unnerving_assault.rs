// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnerving Assault {2}{U/R}
//! Instant
//!
//! Creatures your opponents control get -1/-0 until end of turn if {U} was spent to cast this
//! spell, and creatures you control get +1/+0 until end of turn if {R} was spent to cast this
//! spell. (Do both if {U}{R} was spent.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnnervingAssault
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(
            Condition::SpentMana(mana("{U}")),
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                &[Modification::ModifyPt(-1, 0)],
                Duration::EndOfTurn,
            ),
        ),
        if_then(
            Condition::SpentMana(mana("{R}")),
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[Modification::ModifyPt(1, 0)],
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
