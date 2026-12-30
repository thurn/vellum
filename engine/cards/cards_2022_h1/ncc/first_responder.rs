// Generated from the card store by `just card header`: notes go below the end marker.
//! First Responder {3}{G}
//! Creature — Ogre Citizen, 3/3
//!
//! Vigilance
//! At the beginning of your end step, you may return another creature you control to its owner's
//! hand, then put a number of +1/+1 counters equal to that creature's power on this creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirstResponder
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may_choose(
                you(),
                Objects::Other(&permanents_controlled_by(&you(), creature())),
                Prompt::new(Purpose::Look)
                    .most(1)
                    .places(Place::Hand, Place::None),
            ),
            return_to_hand(those()),
            Effect::AddCounters {
                objects: Objects::This,
                kind: CounterKind::PlusOne,
                count: Amount::Power(those()),
            },
        ])),
    ])
    .card();
