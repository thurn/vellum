// Generated from the card store by `just card header`: notes go below the end marker.
//! Pitchstone Wall {2}{R}
//! Creature — Wall, 2/5
//!
//! Defender (This creature can't attack.)
//! Whenever you discard a card, you may sacrifice this creature. If you do, return the discarded
//! card from your graveyard to your hand.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PitchstoneWall
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::triggered(&Trigger::discards(Players::You)).effect(&sequence(&[
            may(you(), &sacrifice(this())),
            if_then(
                Condition::Did,
                &return_to_hand(Objects::TriggeredOnIn(Zone::Graveyard)),
            ),
        ])),
    ])
    .card();
