// Generated from the card store by `just card header`: notes go below the end marker.
//! Gaze of Pain {1}{B}
//! Sorcery
//!
//! Until end of turn, whenever a creature you control attacks and isn't blocked, you may choose to
//! have it deal damage equal to its power to a target creature. If you do, it assigns no combat
//! damage this turn.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::GazeOfPain
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(
            &Trigger::of(
                TriggerEvent::AttacksAndIsntBlocked,
                Subject::A(creature_you_control()),
            )
            .until(Duration::EndOfTurn),
        )
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            may(
                you(),
                &damage_from(
                    that_card(),
                    &const { Recipients::Permanents(target()) },
                    Amount::Power(that_card()),
                ),
            ),
            if_then(
                if_you_do(),
                &change_rule(
                    &assigns_combat_damage(that_card(), Assigns::Nothing),
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
