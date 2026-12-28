// Generated from the card store by `just card header`: notes go below the end marker.
//! Skittish Valesk {6}{R}
//! Creature — Beast, 5/5
//!
//! At the beginning of your upkeep, flip a coin. If you lose the flip, turn this creature face
//! down.
//! Morph {5}{R} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SkittishValesk
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            flip_coin(you()),
            if_then(if_you_lose_the_flip(), &turn_face_down(this())),
        ])),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{5}{R}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
