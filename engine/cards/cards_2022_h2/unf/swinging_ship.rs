// Generated from the card store by `just card header`: notes go below the end marker.
//! Swinging Ship
//! Artifact — Attraction
//!
//! Visit — After the first combat phase this turn, there's an additional combat phase. At the
//! beginning of that combat, untap all creatures that attacked this turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwingingShip
    .abilities(&[
        visit(&sequence(&[
            Effect::Keyword(&KeywordEffect::Combat(CombatEffect::PhasesAfterFirst(&[
                TurnPhase::Combat,
            ]))),
            delay(1),
        ])),
        Ability::triggered(&Trigger::beginning_of_that_combat()).effect(&Effect::Untap(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AttackedThisTurn,
            ])),
        )),
    ])
    .card();
