// Generated from the card store by `just card header`: notes go below the end marker.
//! Aurelia, the Warleader {2}{R}{R}{W}{W}
//! Legendary Creature — Angel, 3/4
//!
//! Flying, vigilance, haste
//! Whenever Aurelia attacks for the first time each turn, untap all creatures you control. After
//! this phase, there is an additional combat phase.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AureliaTheWarleader
    .keywords(
        Keywords::FLYING
            .union(Keywords::HASTE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .first_time_each_turn()
        .effect(&sequence(&[
            Effect::Untap(permanents(creature_you_control())),
            Effect::Turn(TurnEffect::AdditionalPhases {
                after: TurnPhase::Combat,
                phases: &[TurnPhase::Combat],
                only: None,
            }),
        ]))])
    .card();
