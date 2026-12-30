// Generated from the card store by `just card header`: notes go below the end marker.
//! Wake the Dead {X}{B}{B}
//! Instant
//!
//! Cast this spell only during combat on an opponent's turn.
//! Return X target creature cards from your graveyard to the battlefield. Sacrifice those creatures
//! at the beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WakeTheDead
    .cast_only_if(&Condition::During {
        turn: Some(Players::EachOpponent),
        point: TurnPoint::Phase(TurnPhase::Combat),
    })
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::exactly_x(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                delay_with(1, those()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(1).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
