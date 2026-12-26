// Generated from the card store by `just card header`: notes go below the end marker.
//! Stitched Assistant {2}{U}
//! Creature — Zombie, 3/2
//!
//! Exploit (When this creature enters, you may sacrifice a creature.)
//! When this creature exploits a creature, scry 1, then draw a card. (To scry 1, look at the top
//! card of your library, then you may put that card on the bottom.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StitchedAssistant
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
        .effect(&sequence(&[scry(you(), 1), draw(you(), 1)])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Then])])
    .card();
