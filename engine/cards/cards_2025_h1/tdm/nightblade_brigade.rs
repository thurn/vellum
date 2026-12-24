// Generated from the card store by `just card header`: notes go below the end marker.
//! Nightblade Brigade {2}{B}
//! Creature — Goblin Soldier, 1/3
//!
//! Deathtouch
//! Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior
//! creature token. Sacrifice it at the beginning of the next end step.)
//! When this creature enters, surveil 1. (Look at the top card of your library. You may put it into
//! your graveyard.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::NightbladeBrigade
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::mobilize(&sequence(&Ability::mobilize_steps(
            Amount::Fixed(1),
            1,
            &WARRIOR,
        ))),
        Ability::mobilize_sacrifice(),
        when_enters(&surveil(you(), 1)),
    ])
    .card()
    .creating(&[&WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
