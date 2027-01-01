// Generated from the card store by `just card header`: notes go below the end marker.
//! Fury of the Horde {5}{R}{R}
//! Sorcery
//!
//! You may exile two red cards from your hand rather than pay this spell's mana cost.
//! Untap all creatures that attacked this turn. After this main phase, there is an additional
//! combat phase followed by an additional main phase.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FuryOfTheHorde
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
    .casting(&[CastingOption::Alternative {
        condition: None,
        cost: ManaCost::NONE,
        parts: &[CostPart::exile(2, Zone::Hand, Filter::Colors(Colors::RED))],
    }])
    .card();
