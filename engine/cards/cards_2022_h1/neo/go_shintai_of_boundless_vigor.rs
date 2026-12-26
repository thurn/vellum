// Generated from the card store by `just card header`: notes go below the end marker.
//! Go-Shintai of Boundless Vigor {1}{G}
//! Legendary Enchantment Creature — Shrine, 1/1
//!
//! Trample
//! At the beginning of your end step, you may pay {1}. When you do, put a +1/+1 counter on target
//! Shrine for each Shrine you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GoShintaiOfBoundlessVigor
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Shrine),
            ))
            .effect(&Effect::AddCounters {
                objects: target(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Shrine),
                    Filter::Whose(&Players::You),
                ]))),
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
