// Generated from the card store by `just card header`: notes go below the end marker.
//! Fluctuator {2}
//! Artifact
//!
//! Cycling abilities you activate cost {2} less to activate.
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fluctuator
    .abilities(&[Ability::rule_change(&RuleChange::ability_costs(
        Players::You,
        AbilityCost {
            sources: AbilitySources::Any,
            mana_abilities: false,
            less: 2,
            min_mana: 0,
            more: 0,
            only: CostedAbilities::Cycling,
            targeting: None,
        },
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FLUCTUATOR: &str = Card::Fluctuator;
    const HEALER: &str = Card::DrannithHealer;
    const TUSKER: &str = Card::KrosanTusker;
    const TACTICS: &str = Card::IntimidationTactics;
    const FLAGSHIP: &str = Card::ValorsFlagship;
    /// "Cycling—Pay 2 life", so its holder always has something to do.
    const WRAITH: &str = Card::StreetWraith;
    const SWAMP: &str = Card::Swamp;
    const PLAINS: &str = Card::Plains;
    const CYCLING: u8 = 1;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Fluctuator takes {2} off a cycling cost of {3}")
            .interaction(&[TACTICS])
            .battlefield(P0, &[FLUCTUATOR, SWAMP, SWAMP])
            .hand(P0, &[TACTICS])
            .actions(&[
                ME.activates(TACTICS, CYCLING),
                ME.tapped(SWAMP, 1),
                Resolve,
                ME.has(Zone::Graveyard, TACTICS, 1),
            ]),
        Scenario::new("One Fluctuator leaves {1} of a cycling cost of {3}")
            .interaction(&[TACTICS, HEALER])
            .battlefield(P0, &[FLUCTUATOR])
            // The Healer's {1} becomes {0}, so its holder has something to do.
            .hand(P0, &[TACTICS, HEALER])
            .actions(&[ME.can_activate(TACTICS, false)]),
        Scenario::new("Two Fluctuators take off {4}, and never more than the cost has")
            .interaction(&[TACTICS])
            .battlefield(P0, &[FLUCTUATOR, FLUCTUATOR])
            .hand(P0, &[TACTICS])
            .actions(&[
                ME.activates(TACTICS, CYCLING),
                Resolve,
                ME.has(Zone::Graveyard, TACTICS, 1),
            ]),
        Scenario::new("A cycling cost of {1} becomes {0}")
            .interaction(&[HEALER])
            .battlefield(P0, &[FLUCTUATOR])
            .hand(P0, &[HEALER])
            .actions(&[
                ME.activates(HEALER, CYCLING),
                Resolve,
                ME.has(Zone::Graveyard, HEALER, 1),
            ]),
        // See CR 118.7a: only the generic part of the cost is reduced.
        Scenario::new("Fluctuator leaves the {G} of a cycling cost")
            .interaction(&[TUSKER, HEALER])
            .battlefield(P0, &[FLUCTUATOR, SWAMP, SWAMP, SWAMP])
            .hand(P0, &[TUSKER, HEALER])
            .actions(&[ME.can_activate(TUSKER, false)]),
        Scenario::new("Fluctuator lowers a cycling cost once its X is announced")
            .interaction(&[FLAGSHIP])
            .battlefield(P0, &[FLUCTUATOR, PLAINS, PLAINS, PLAINS])
            .hand(P0, &[FLAGSHIP])
            .actions(&[
                ME.activates(FLAGSHIP, CYCLING),
                ME.x(2),
                ME.tapped(PLAINS, 3),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, FLAGSHIP, 1),
            ]),
        Scenario::new("Fluctuator does not lower an opponent's cycling cost")
            .interaction(&[HEALER, WRAITH])
            .battlefield(P0, &[FLUCTUATOR])
            .hand(P1, &[HEALER, WRAITH])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.can_activate(HEALER, false),
            ]),
    ];
}
