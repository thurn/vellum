// Generated from the card store by `just card header`: notes go below the end marker.
//! Donatello, Rad Scientist {5}{U}
//! Legendary Creature — Mutant Ninja Turtle, 5/6
//!
//! Vigilance (Attacking doesn't cause this creature to tap.)
//! When Donatello enters, tap up to three target creatures your opponents control. Put a stun
//! counter on each of them. (If a permanent with a stun counter would become untapped, remove one
//! from it instead.)
// End of the generated card header.
// Provisional (unread 2f87a1bdf345, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DonatelloRadScientist
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to(
            3,
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::EachOpponent),
            ]),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            add_counters(target(), CounterKind::Stun, 1),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::Stop])
        .refers(&[(1, Reference::It)])])
    .card();
