// Generated from the card store by `just card header`: notes go below the end marker.
//! Cache Raiders {3}{U}{U}
//! Creature — Merfolk Rogue, 4/4
//!
//! At the beginning of your upkeep, return a permanent you control to its owner's hand.
// End of the generated card header.
// Provisional (unread 7e54a03e07f9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CacheRaiders
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            choose(
                you(),
                cards_in(Zone::Battlefield, &you(), Filter::Any),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
        ])),
    ])
    .card();
