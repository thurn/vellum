// Generated from the card store by `just card header`: notes go below the end marker.
//! Olag and Miau, New Friends {W}{B}{G}
//! Legendary Creature — Zombie Cat, 3/3
//!
//! Whenever another Zombie you control enters, put a +1/+1 counter on target Cat you control.
//! Whenever another Cat you control enters, put a +1/+1 counter on target Zombie you control.
//! At the beginning of your end step, each opponent loses life equal to the number of tapped Cats
//! and/or Zombies you control.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Zombie),
        Filter::Whose(&Players::You),
    ])),
);
const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Cat),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::OlagAndMiauNewFriends
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Subtype(Subtype::Cat), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&TRIGGER_1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Subtype(Subtype::Zombie),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&Effect::LoseLife {
            player: each_opponent(),
            amount: Amount::Count(&permanents(Filter::All(&[
                Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Cat),
                    Filter::Subtype(Subtype::Zombie),
                ]),
                Filter::Whose(&Players::You),
                Filter::Tapped,
            ]))),
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
