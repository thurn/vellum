// Generated from the card store by `just card header`: notes go below the end marker.
//! Reckless Lackey {R}
//! Creature — Goblin Pirate, 1/2
//!
//! First strike, haste
//! {2}{R}, Sacrifice this creature: Draw a card and create a Treasure token. (It's an artifact with
//! "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::RecklessLackey
    .keywords(Keywords::FIRST_STRIKE.union(Keywords::HASTE))
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{R}"), &[CostPart::SACRIFICE]))
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                draw(you(), 1),
                create_tokens(you(), &TREASURE, 1),
            ])),
    ])
    .card()
    .creating(&[&TREASURE]);
