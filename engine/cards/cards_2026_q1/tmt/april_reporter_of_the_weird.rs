// Generated from the card store by `just card header`: notes go below the end marker.
//! April, Reporter of the Weird {2}{U}
//! Legendary Creature — Human Detective, 2/2
//!
//! Whenever April deals combat damage to a player, draw that many cards, then discard a card.
// End of the generated card header.
// Phase draft c5cc5b70b72f: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AprilReporterOfTheWeird
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            Effect::Draw {
                player: you(),
                count: Amount::Carried,
            },
            discard(you(), 1),
        ])),
    ])
    .card();
