// Generated from the card store by `just card header`: notes go below the end marker.
//! Waves of Aggression {3}{R/W}{R/W}
//! Sorcery
//!
//! Untap all creatures that attacked this turn. After this main phase, there is an additional
//! combat phase followed by an additional main phase.
//! Retrace (You may cast this card from your graveyard by discarding a land card in addition to
//! paying its other costs.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WavesOfAggression
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Untap(permanents(Filter::All(&[
            creature(),
            Filter::AttackedThisTurn,
        ]))),
        Effect::Turn(TurnEffect::AdditionalPhases {
            after: TurnPhase::Main,
            phases: &[TurnPhase::Combat, TurnPhase::Main],
            only: None,
        }),
    ]))])
    .casting(&[CastingOption::Retrace])
    .card();
