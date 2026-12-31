// Generated from the card store by `just card header`: notes go below the end marker.
//! Gorilla War Cry {1}{R}
//! Instant
//!
//! Cast this spell only during combat before blockers are declared.
//! All creatures gain menace until end of turn. (They can't be blocked except by two or more
//! creatures.)
//! Draw a card at the beginning of the next turn's upkeep.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GorillaWarCry
    .cast_only_if(&Condition::All(&[
        Condition::During {
            turn: None,
            point: TurnPoint::Phase(TurnPhase::Combat),
        },
        Condition::During {
            turn: None,
            point: TurnPoint::BeforeStep(TurnStep::DeclareBlockers),
        },
    ]))
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            modify(
                permanents(Filter::Types(Types::CREATURE)),
                &[Modification::AddKeywords(Keywords::MENACE)],
                Duration::EndOfTurn,
            ),
            delay(1),
        ])),
        Ability::triggered(&Trigger::next_turn_step(TurnStep::Upkeep)).effect(&draw(you(), 1)),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
