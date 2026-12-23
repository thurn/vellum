// Generated from the card store by `just card header`: notes go below the end marker.
//! Fire Nation Warship {3}
//! Artifact — Vehicle, 4/4
//!
//! Reach
//! When this Vehicle dies, create a Clue token. (It's an artifact with "{2}, Sacrifice this token:
//! Draw a card.")
//! Crew 2 (Tap any number of creatures you control with total power 2 or more: This Vehicle becomes
//! an artifact creature until end of turn.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

pub static CARD: CardDef = Printed::FireNationWarship
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&create_tokens(you(), &CLUE, 1)),
        Ability::crew(2),
    ])
    .card()
    .creating(&[&CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
