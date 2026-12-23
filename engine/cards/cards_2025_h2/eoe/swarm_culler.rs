// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarm Culler {3}{B}
//! Creature — Insect Warrior, 2/4
//!
//! Flying
//! Whenever this creature becomes tapped, you may sacrifice another creature or artifact. If you
//! do, draw a card.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SwarmCuller
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED).effect(&sequence(&[
            may(
                you(),
                &sacrifice_another(you(), Filter::Types(Types::CREATURE.union(Types::ARTIFACT))),
            ),
            if_then(if_you_do(), &draw(you(), 1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
