// Generated from the card store by `just card header`: notes go below the end marker.
//! Venerated Stormsinger {3}{B}
//! Creature — Orc Cleric, 3/3
//!
//! Mobilize 1 (Whenever this creature attacks, create a tapped and attacking 1/1 red Warrior
//! creature token. Sacrifice it at the beginning of the next end step.)
//! Whenever this creature or another creature you control dies, each opponent loses 1 life and you
//! gain 1 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::{Subject, TriggerEvent};

pub static WARRIOR: CardDef = Token::WarriorToken.card();

pub static CARD: CardDef = Printed::VeneratedStormsinger
    .abilities(&[
        Ability::mobilize(&sequence(&Ability::mobilize_steps(
            Amount::Fixed(1),
            1,
            &WARRIOR,
        ))),
        Ability::mobilize_sacrifice(),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::ThisOr(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
        ))
        .effect(&sequence(&[
            lose_life(Players::EachOpponent, 1),
            gain_life(you(), 1),
        ])),
    ])
    .card()
    .creating(&[&WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
