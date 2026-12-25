// Generated from the card store by `just card header`: notes go below the end marker.
//! Renegade Silent {3}{U}
//! Creature — Alien Horror, 3/3
//!
//! At the beginning of your end step, goad up to one target creature you don't control and put a
//! +1/+1 counter on this creature. This creature phases out. (Treat it and anything attached to it
//! as though they don't exist until your next turn.)
// End of the generated card header.
// Provisional (unread 55784c19ba83, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RenegadeSilent
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ]),
            ))
            .effect(&sequence(&[
                goad(target()),
                add_counters(this(), CounterKind::PlusOne, 1),
                phase_out(this()),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
