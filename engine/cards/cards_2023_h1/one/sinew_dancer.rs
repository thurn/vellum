// Generated from the card store by `just card header`: notes go below the end marker.
//! Sinew Dancer {W}
//! Creature — Phyrexian Soldier, 1/1
//!
//! {3}{W}, {T}: Tap target creature.
//! Corrupted — {W}, {T}: Tap target creature. Activate only if an opponent has three or more poison
//! counters.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "An opponent has three or more poison counters."
const CORRUPTED: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::PlayerCounters(Players::You, CounterKind::Poison),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::SinewDancer
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&Effect::Tap(target())),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .only_if(&CORRUPTED)
            .effect(&Effect::Tap(target())),
    ])
    .flavor_words(&[FlavorWord::new(1, "Corrupted")])
    .card();
