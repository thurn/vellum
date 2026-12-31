// Generated from the card store by `just card header`: notes go below the end marker.
//! Gratuitous Violence {2}{R}{R}{R}
//! Enchantment
//!
//! If a creature you control would deal damage to a permanent or player, it deals double that
//! damage instead.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GratuitousViolence
    .abilities(&[Ability::replacing(&damage_times(
        &DamageMatch {
            source: creature_you_control(),
            to: None,
            combat: None,
        },
        2,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Gratuitous Violence doubles Wurmcoil Engine's damage and its lifelink")
            .interaction(&[Card::WurmcoilEngine])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::WurmcoilEngine, Card::GratuitousViolence])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, Card::WurmcoilEngine),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: Card::WurmcoilEngine,
                    count: 1,
                }),
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 8,
                }),
                Action::assert(Assertion::Life {
                    player: P0,
                    life: 32,
                }),
            ]),
        Scenario::new("Gratuitous Violence doubles Elvish Visionary's combat damage")
            .interaction(&[Card::ElvishVisionary])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::GratuitousViolence, Card::ElvishVisionary])
            .library(P0, &[Card::Island; 20])
            .library(P1, &[Card::Island; 20])
            .actions(&[
                Action::choose(P0, DecisionKind::Attacker, Card::ElvishVisionary),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 18,
                }),
            ]),
    ];
}
