// Generated from the card store by `just card header`: notes go below the end marker.
//! Sadistic Augermage {2}{B}
//! Creature — Human Wizard, 3/1
//!
//! When this creature dies, each player puts a card from their hand on top of their library.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SadisticAugermage
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&put_back(Players::EachPlayer, 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
