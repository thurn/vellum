// Generated from the card store by `just card header`: notes go below the end marker.
//! Swarming of Moria {2}{R}
//! Sorcery
//!
//! Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any
//! color.")
//! Amass Orcs 2. (Put two +1/+1 counters on an Army you control. It's also an Orc. If you don't
//! control an Army, create a 0/0 black Orc Army creature token first.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::SwarmingOfMoria
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &TREASURE, 1),
        amass(crate::tokens::ORCS, 2),
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Stop])])
    .card()
    .creating(&[&TREASURE, &crate::tokens::ORC_ARMY]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
