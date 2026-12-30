// Generated from the card store by `just card header`: notes go below the end marker.
//! Bite of the Black Rose {3}{B}
//! Sorcery
//!
//! Will of the council — Starting with you, each player votes for sickness or psychosis. If
//! sickness gets more votes, creatures your opponents control get -2/-2 until end of turn. If
//! psychosis gets more votes or the vote is tied, each opponent discards two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SICKNESS: Amount = Amount::Votes(0);
const PSYCHOSIS: Amount = Amount::Votes(1);

pub static CARD: CardDef = Printed::BiteOfTheBlackRose
    .abilities(&[Ability::spell().effect(&Effect::vote(
        &["sickness", "psychosis"],
        &if_else(
            Condition::Compare(SICKNESS, Comparison::MoreThan, PSYCHOSIS),
            &modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ])),
                &[Modification::ModifyPt(-2, -2)],
                Duration::EndOfTurn,
            ),
            &discard(Players::EachOpponent, 2),
        ),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
