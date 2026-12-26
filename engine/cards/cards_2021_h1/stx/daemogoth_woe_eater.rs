// Generated from the card store by `just card header`: notes go below the end marker.
//! Daemogoth Woe-Eater {1}{B}{B/G}{G}
//! Creature — Demon, 7/6
//!
//! At the beginning of your upkeep, sacrifice a creature.
//! When you sacrifice this creature, each opponent discards a card, you draw a card, and you gain 2
//! life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::DaemogothWoeEater
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&sacrifice_chosen(you(), Filter::Types(Types::CREATURE), 1)),
        Ability::triggered(&Trigger::sacrifices(Players::You, Subject::This)).effect(&sequence(&[
            discard(each_opponent(), 1),
            draw(you(), 1),
            gain_life(you(), 2),
        ])),
    ])
    .card();
