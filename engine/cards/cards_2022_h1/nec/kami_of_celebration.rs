// Generated from the card store by `just card header`: notes go below the end marker.
//! Kami of Celebration {4}{R}
//! Creature — Spirit, 3/3
//!
//! Whenever a modified creature you control attacks, exile the top card of your library. You may
//! play that card this turn. (Equipment, Auras you control, and counters are modifications.)
//! Whenever you cast a spell from exile, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (unread 1aa4d0399bfd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Attacks,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Modified,
    ])),
);

pub static CARD: CardDef = Printed::KamiOfCelebration
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
        Ability::triggered(&const { Trigger::casts_from(Players::You, Filter::Any, Zone::Exile) })
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
