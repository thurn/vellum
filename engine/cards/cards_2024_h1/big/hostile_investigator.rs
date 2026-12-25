// Generated from the card store by `just card header`: notes go below the end marker.
//! Hostile Investigator {3}{B}
//! Creature — Ogre Rogue Detective, 4/3
//!
//! When this creature enters, target opponent discards a card.
//! Whenever one or more players discard one or more cards, investigate. This ability triggers only
//! once each turn. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};

pub static CARD: CardDef = Printed::HostileInvestigator
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&discard(target_player(), 1)),
        Ability::triggered(&Trigger::discards(Players::EachPlayer).batched())
            .effect(&investigate())
            .triggers_once_each_turn(),
    ])
    .card()
    .creating(&[&CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
