// Generated from the card store by `just card header`: notes go below the end marker.
//! Vigorbloom Charm {G}{W}
//! Instant
//!
//! Choose one —
//! • Target permanent you control gains hexproof and indestructible until end of turn.
//! • You draw a card and gain 3 life.
//! • Put a +1/+1 counter on target creature you control. Then it fights target creature an opponent
//! controls. (Each deals damage equal to its power to the other.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VigorbloomCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::HEXPROOF.union(Keywords::INDESTRUCTIBLE),
                )],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::permanent(yours())],
        ),
        Mode::new(&sequence(&[draw(you(), 1), gain_life(you(), 3)]), &[]),
        Mode::new(
            &sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                fight(target(), nth_target(1)),
            ]),
            &[
                TargetSpec::permanent(creature_you_control()),
                TargetSpec::permanent(Filter::All(&[
                    creature(),
                    Filter::Whose(&Players::EachOpponent),
                ])),
            ],
        ),
    ]))])
    .card();
