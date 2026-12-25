// Generated from the card store by `just card header`: notes go below the end marker.
//! Stormfist Crusader {B}{R}
//! Creature — Human Knight, 2/2
//!
//! Menace
//! At the beginning of your upkeep, each player draws a card and loses 1 life.
// End of the generated card header.
// Provisional (unread d016b7acfcc5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormfistCrusader
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            draw(each_player(), 1),
            lose_life(each_player(), 1),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
