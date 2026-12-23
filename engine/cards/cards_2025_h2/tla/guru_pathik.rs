// Generated from the card store by `just card header`: notes go below the end marker.
//! Guru Pathik {2}{G/U}{G/U}
//! Legendary Creature — Human Monk Ally, 2/4
//!
//! When Guru Pathik enters, look at the top five cards of your library. You may reveal a Lesson,
//! Saga, or Shrine card from among them and put it into your hand. Put the rest on the bottom of
//! your library in a random order.
//! Whenever you cast a Lesson, Saga, or Shrine spell, put a +1/+1 counter on another target
//! creature you control.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LESSON_SAGA_OR_SHRINE: Filter = Filter::AnyOf(&[
    Filter::Subtype(Subtype::Lesson),
    Filter::Subtype(Subtype::Saga),
    Filter::Subtype(Subtype::Shrine),
]);

pub static CARD: CardDef = Printed::GuruPathik
    .abilities(&[
        when_enters(&dig(
            you(),
            5,
            Taken::Choose(&may_reveal_into_hand(LESSON_SAGA_OR_SHRINE)),
            LibraryOrder::Random,
        )),
        Ability::triggered(&Trigger::casts(Players::You, LESSON_SAGA_OR_SHRINE))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[creature(), yours()]),
                )
                .other(),
            )
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .card();
