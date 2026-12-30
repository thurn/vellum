// Generated from the card store by `just card header`: notes go below the end marker.
//! Indominus Rex, Alpha {1}{U/B}{U/B}{G}{G}
//! Legendary Creature — Dinosaur Mutant, 6/6
//!
//! As Indominus Rex enters, discard any number of creature cards. It enters with a flying counter
//! on it if a card discarded this way has flying. The same is true for first strike, double strike,
//! deathtouch, hexproof, haste, indestructible, lifelink, menace, reach, trample, and vigilance.
//! When Indominus Rex enters, draw a card for each counter on it.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const KEYWORD_COUNTERS: &[CounterKind] = &[
    CounterKind::Flying,
    CounterKind::FirstStrike,
    CounterKind::DoubleStrike,
    CounterKind::Deathtouch,
    CounterKind::Hexproof,
    CounterKind::Haste,
    CounterKind::Indestructible,
    CounterKind::Lifelink,
    CounterKind::Menace,
    CounterKind::Reach,
    CounterKind::Trample,
    CounterKind::Vigilance,
];

pub static CARD: CardDef = Printed::IndominusRexAlpha
    .abilities(&[
        Ability::replacing(&Replacement::discard_as_enters_for_keyword_counters(
            &creature(),
            KEYWORD_COUNTERS,
        )),
        Ability::triggered(&Trigger::ENTERS).effect(&Effect::Draw {
            player: you(),
            count: Amount::AllCounters(&Objects::This),
        }),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
