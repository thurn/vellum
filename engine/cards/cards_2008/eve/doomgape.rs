// Generated from the card store by `just card header`: notes go below the end marker.
//! Doomgape {4}{B/G}{B/G}{B/G}
//! Creature — Elemental, 10/10
//!
//! Trample
//! At the beginning of your upkeep, sacrifice a creature. You gain life equal to that creature's
//! toughness.
// End of the generated card header.
// Provisional (unread cda104b341d8, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Doomgape
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1),
            Effect::GainLife {
                player: you(),
                amount: Amount::Toughness(Objects::Sacrificed),
            },
        ])),
    ])
    .card();
