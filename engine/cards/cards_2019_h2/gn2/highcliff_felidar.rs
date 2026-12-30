// Generated from the card store by `just card header`: notes go below the end marker.
//! Highcliff Felidar {5}{W}{W}
//! Creature — Cat Beast, 5/5
//!
//! Vigilance
//! When this creature enters, for each opponent, choose a creature with the greatest power among
//! creatures that player controls. Destroy those creatures.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HighcliffFelidar
    .keywords(Keywords::VIGILANCE)
    .abilities(&[when_enters(&sequence(&[
        Effect::Choice(ChoiceEffect::ChooseOneForEachPlayer {
            players: each_opponent(),
            among: Filter::All(&[
                creature(),
                Filter::GreatestOfController(Stat::Power, Types::CREATURE),
            ]),
            prompt: Prompt::new(Purpose::Choose).most(1),
        }),
        destroy(those()),
    ]))])
    .card();
