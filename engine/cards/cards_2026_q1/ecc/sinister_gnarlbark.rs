// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinister Gnarlbark {2}{B}
//! Creature — Treefolk Warlock, 0/4
//!
//! At the beginning of your end step, draw a card and blight 1. (Put a -1/-1 counter on a creature
//! you control.)
// End of the generated card header.
// Provisional (unread cfb3eaddf998, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SinisterGnarlbark
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            draw(you(), 1),
            Effect::Keyword(&KeywordEffect::Blight {
                player: Players::You,
                count: Amount::Fixed(1),
            }),
        ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
