// Generated from the card store by `just card header`: notes go below the end marker.
//! Byway Barterer {2}{R}
//! Creature — Raccoon Rogue, 3/3
//!
//! Menace
//! Whenever you expend 4, you may discard your hand. If you do, draw two cards. (You expend 4 as
//! you spend your fourth total mana to cast spells during a turn.)
// End of the generated card header.
// Provisional (unread 562ccd89102f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BywayBarterer
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::expends(Players::You, 4)).effect(&sequence(&[
            may(
                you(),
                &Effect::Discard {
                    player: you(),
                    count: Amount::Count(&hand_of(&Players::You)),
                },
            ),
            if_then(Condition::Did, &draw(you(), 2)),
        ])),
    ])
    .card();
