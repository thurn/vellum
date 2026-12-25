// Generated from the card store by `just card header`: notes go below the end marker.
//! Snaremaster Sprite {U}
//! Creature — Faerie Wizard, 1/1
//!
//! Flying
//! When this creature enters, you may pay {2}. When you do, tap target creature an opponent
//! controls and put a stun counter on it. (If a permanent with a stun counter would become
//! untapped, remove one from it instead.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SnaremasterSprite
    .keywords(Keywords::FLYING)
    .abilities(&[
        when_enters(&sequence(&[
            may_pay(you(), mana("{2}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::Tap(target()),
                add_counters(target(), CounterKind::Stun, 1),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
