// Generated from the card store by `just card header`: notes go below the end marker.
//! Volatile Stormdrake {1}{U}
//! Creature — Drake, 3/2
//!
//! Flying, hexproof from activated and triggered abilities
//! When this creature enters, exchange control of this creature and target creature an opponent
//! controls. If you do, you get {E}{E}{E}{E}, then sacrifice that creature unless you pay an amount
//! of {E} equal to its mana value.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolatileStormdrake
    .keywords(Keywords::FLYING.union(Keywords::HEXPROOF_FROM_ABILITIES))
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::permanent(Filter::All(&[
            creature(),
            Filter::Whose(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            exchange_control(this(), target()),
            if_then(
                if_you_do(),
                &sequence(&[
                    add_player_counters(you(), CounterKind::Energy, 4),
                    unless(
                        &sacrifice(target()),
                        you(),
                        Cost::part(&CostPart::PayCountersFor(
                            CounterKind::Energy,
                            &Amount::ManaValue(target()),
                        )),
                    ),
                ]),
            ),
        ]))])
    .card();
