// Generated from the card store by `just card header`: notes go below the end marker.
//! It That Betrays {12}
//! Creature — Eldrazi, 11/11
//!
//! Annihilator 2 (Whenever this creature attacks, defending player sacrifices two permanents of
//! their choice.)
//! Whenever an opponent sacrifices a nontoken permanent, put that card onto the battlefield under
//! your control.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::{PutOnto, Subject};

pub static CARD: CardDef = Printed::ItThatBetrays
    .abilities(&[
        Ability::annihilator(2),
        Ability::triggered(
            &const {
                Trigger::sacrifices(
                    Players::EachOpponent,
                    Subject::A(Filter::All(&[
                        Filter::Types(Types::PERMANENT),
                        Filter::Not(&Filter::Token),
                    ])),
                )
            },
        )
        .effect(&put_onto_battlefield(&PutOnto {
            under: Some(you()),
            ..onto_battlefield(Objects::TriggeredOnIn(Zone::Graveyard))
        })),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
