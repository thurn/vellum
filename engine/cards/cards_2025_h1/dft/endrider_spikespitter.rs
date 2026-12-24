// Generated from the card store by `just card header`: notes go below the end marker.
//! Endrider Spikespitter {3}{R}
//! Creature — Human Mercenary, 3/4
//!
//! Reach
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Max speed — At the beginning of your upkeep, exile the top card of your library. You may play
//! that card this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EndriderSpikespitter
    .keywords(Keywords::REACH)
    .abilities(&[
        Ability::start_your_engines(),
        Ability::max_speed(
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(
                &[
                    exile(top_of_library(&you(), 1)),
                    permit_cast(
                        you(),
                        those(),
                        Duration::EndOfTurn,
                        CastTerms::PLAIN.played().worded_this_turn(),
                    ),
                ],
            )),
        ),
    ])
    .card();
