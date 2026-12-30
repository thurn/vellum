// Generated from the card store by `just card header`: notes go below the end marker.
//! Dalek Drone {3}{B}{B}
//! Artifact Creature — Dalek, 3/3
//!
//! Flying, menace
//! Exterminate! — When this creature enters, destroy target creature an opponent controls. That
//! player loses 3 life.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DalekDrone
    .keywords(Keywords::FLYING.union(Keywords::MENACE))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            lose_life(controller_of(target()), 3),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Exterminate!")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
