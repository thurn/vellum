// Generated from the card store by `just card header`: notes go below the end marker.
//! Crystalline Giant {3}
//! Artifact Creature — Giant, 3/3
//!
//! At the beginning of combat on your turn, choose a kind of counter at random that this creature
//! doesn't have on it from among flying, first strike, deathtouch, hexproof, lifelink, menace,
//! reach, trample, vigilance, and +1/+1. Put a counter of that kind on this creature.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrystallineGiant
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &Effect::Counters(CounterEffect::AddRandomMissingCounter {
                objects: this(),
                kinds: &[
                    CounterKind::Flying,
                    CounterKind::FirstStrike,
                    CounterKind::Deathtouch,
                    CounterKind::Hexproof,
                    CounterKind::Lifelink,
                    CounterKind::Menace,
                    CounterKind::Reach,
                    CounterKind::Trample,
                    CounterKind::Vigilance,
                    CounterKind::PlusOne,
                ],
            }),
        ),
    ])
    .card();
