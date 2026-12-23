// Generated from the card store by `just card header`: notes go below the end marker.
//! Callous Inspector {B}
//! Creature — Human Soldier, 1/1
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature dies, it deals 1 damage to you. Create a Clue token. (It's an artifact with
//! "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

static CALLOUS_DEATH: Effect =
    sequence(&[deal_damage_to(you(), 1), create_tokens(you(), &CLUE, 1)]);

pub static CARD: CardDef = Printed::CallousInspector
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::triggered(&Trigger::DIES).effect(&CALLOUS_DEATH)])
    .card()
    .creating(&[&CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
