// Generated from the card store by `just card header`: notes go below the end marker.
//! Take the Bait {2}{R}{W}
//! Instant
//!
//! Cast this spell only during combat on an opponent's turn.
//! Prevent all combat damage that would be dealt to you and planeswalkers you control this turn.
//! Untap all attacking creatures and goad them. After this phase, there is an additional combat
//! phase.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static YOUR_PLANESWALKERS: Filter = Filter::All(&[Filter::Types(Types::PLANESWALKER), yours()]);

pub static CARD: CardDef = Printed::TakeTheBait
    .cast_only_if(&Condition::During {
        turn: Some(Players::EachOpponent),
        point: TurnPoint::Phase(TurnPhase::Combat),
    })
    .abilities(&[Ability::spell().effect(&sequence(&[
        prevent_damage(
            Recipients::Both(you(), permanents(YOUR_PLANESWALKERS)),
            Prevention::All,
            None,
            PreventSide::To,
            true,
        ),
        Effect::Untap(permanents(Filter::All(&[creature(), Filter::Attacking]))),
        goad(those()),
        Effect::Turn(TurnEffect::AdditionalPhases {
            after: TurnPhase::Combat,
            phases: &[TurnPhase::Combat],
            only: None,
        }),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop, Join::And])])
    .card();
