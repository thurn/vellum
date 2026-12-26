// Generated from the card store by `just card header`: notes go below the end marker.
//! Mindleech Ghoul {1}{B}
//! Creature — Zombie, 2/2
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, each opponent exiles a card from their hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

pub static CARD: CardDef = Printed::MindleechGhoul
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(&const { Trigger::of(TriggerEvent::Exploits, Subject::This) }).effect(
            &for_each_player(
                Players::EachOpponent,
                &sequence(&[
                    choose(
                        that_player(),
                        hand_of(&that_player()),
                        Prompt::new(Purpose::Choose)
                            .most(1)
                            .places(Place::Exile, Place::None),
                    ),
                    exile(those()),
                ]),
            ),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
