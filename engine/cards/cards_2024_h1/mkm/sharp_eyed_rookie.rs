// Generated from the card store by `just card header`: notes go below the end marker.
//! Sharp-Eyed Rookie {1}{G}
//! Creature — Human Detective, 2/2
//!
//! Vigilance
//! Whenever a creature you control enters, if its power is greater than this creature's power or
//! its toughness is greater than this creature's toughness, put a +1/+1 counter on this creature
//! and investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a
//! card.")
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{CLUE, investigate};
use vellum_card::Subject;

static A_CREATURE_OF_YOURS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

/// "If its power is greater than this creature's power or its toughness is greater than this
/// creature's toughness."
static BIGGER: Condition = Condition::Any(&[
    Condition::Compare(
        Amount::Power(Objects::TriggeredOn),
        Comparison::MoreThan,
        Amount::Power(Objects::This),
    ),
    Condition::Compare(
        Amount::Toughness(Objects::TriggeredOn),
        Comparison::MoreThan,
        Amount::Toughness(Objects::This),
    ),
]);

pub static CARD: CardDef = Printed::SharpEyedRookie
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&A_CREATURE_OF_YOURS)
        .only_if(&BIGGER)
        .effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 1),
            investigate(),
        ]))])
    .card()
    .creating(&[&CLUE]);
