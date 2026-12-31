// Generated from the card store by `just card header`: notes go below the end marker.
//! Consuming Ferocity {1}{R}
//! Enchantment — Aura
//!
//! Enchant non-Wall creature
//! Enchanted creature gets +1/+0.
//! At the beginning of your upkeep, put a +1/+0 counter on enchanted creature. If that creature has
//! three or more +1/+0 counters on it, it deals damage equal to its power to its controller, then
//! destroy that creature and it can't be regenerated.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AT_LEAST_THREE: Condition = Condition::Compare(
    Amount::Counters(Objects::AttachedTo, CounterKind::PlusOnePlusZero),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::ConsumingFerocity
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Wall)),
        ]))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            add_counters(Objects::AttachedTo, CounterKind::PlusOnePlusZero, 1),
            if_then(
                AT_LEAST_THREE,
                &sequence(&[
                    damage_from(
                        Objects::AttachedTo,
                        &Recipients::Players(Players::ControllerOf(Objects::AttachedTo)),
                        Amount::Power(Objects::AttachedTo),
                    ),
                    destroy_without_regeneration(Objects::AttachedTo),
                ]),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
