// Generated from the card store by `just card header`: notes go below the end marker.
//! Biomechan Engineer {G}{U}
//! Creature — Insect Artificer, 2/2
//!
//! When this creature enters, create a Lander token. (It's an artifact with "{2}, {T}, Sacrifice
//! this token: Search your library for a basic land card, put it onto the battlefield tapped, then
//! shuffle.")
//! {8}: Draw two cards and create a 2/2 colorless Robot artifact creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::LANDER;

static ROBOT: CardDef = Token::RobotTokenC22.card();

pub static CARD: CardDef = Printed::BiomechanEngineer
    .abilities(&[
        when_enters(&create_tokens(you(), &LANDER, 1)),
        Ability::activated(Cost::mana(mana("{8}"))).effect(&sequence(&[
            draw(you(), 2),
            create_tokens(you(), &ROBOT, 1),
        ])),
    ])
    .card()
    .creating(&[&ROBOT, &LANDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
