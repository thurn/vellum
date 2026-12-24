// Generated from the card store by `just card header`: notes go below the end marker.
//! Shock Brigade {1}{R}
//! Creature — Goblin Soldier, 1/3
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior
//! creature token. Sacrifice it at the beginning of the next end step.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::ShockBrigade
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::mobilize(&sequence(&Ability::mobilize_steps(
            Amount::Fixed(1),
            1,
            &WARRIOR,
        ))),
        Ability::mobilize_sacrifice(),
    ])
    .card()
    .creating(&[&WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
