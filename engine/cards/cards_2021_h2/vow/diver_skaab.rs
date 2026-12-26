// Generated from the card store by `just card header`: notes go below the end marker.
//! Diver Skaab {3}{U}{U}
//! Creature — Zombie, 3/5
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, target creature's owner puts it on their choice of the
//! top or bottom of their library.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiverSkaab
    .abilities(&[
        Ability::exploit(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Exploits,
                    vellum_card::Subject::This,
                )
            },
        )
        .target(&TargetSpec::creature())
        .effect(&put_into_library(target(), LibraryPosition::TopOrBottom)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
