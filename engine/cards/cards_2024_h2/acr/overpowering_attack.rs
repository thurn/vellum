// Generated from the card store by `just card header`: notes go below the end marker.
//! Overpowering Attack {3}{R}{R}
//! Sorcery
//!
//! Freerunning {2}{R} (You may cast this spell for its freerunning cost if you dealt combat damage
//! to a player this turn with an Assassin or commander.)
//! Untap all creatures you control that attacked this turn. If it's your main phase, there is an
//! additional combat phase after this phase, followed by an additional main phase.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OverpoweringAttack
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Untap(permanents(Filter::All(&[
            creature_you_control(),
            Filter::AttackedThisTurn,
        ]))),
        if_then(
            Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Phase(TurnPhase::Main),
            },
            &Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Main,
                phases: &[TurnPhase::Combat, TurnPhase::Main],
                only: None,
            }),
        ),
    ]))])
    .casting(&[CastingOption::keyed(
        CostKeyword::Freerunning,
        mana("{2}{R}"),
    )])
    .card();
