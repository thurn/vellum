// Generated from the card store by `just card header`: notes go below the end marker.
//! Advancing the Spirit {2}{G}
//! Enchantment
//!
//! When this enchantment enters, draw a card.
//! You may pay {0} rather than pay the power-up cost of the first power-up ability you activate
//! during each of your turns.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AdvancingTheSpirit
    .abilities(&[
        when_enters(&draw(you(), 1)),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost::FIRST_POWER_UP_FREE,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPIRIT: &str = Card::AdvancingTheSpirit;
    const BRAWLER: &str = Card::BraveBrawler;
    const VILLAIN: &str = Card::VolcanicVillain;
    const PLAINS: &str = Card::Plains;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The first power-up ability of a turn is free and the second is not")
            .interaction(&[BRAWLER, VILLAIN])
            .battlefield(P0, &[SPIRIT, BRAWLER, VILLAIN, PLAINS])
            .actions(&[
                ME.activates(BRAWLER, 0),
                Resolve,
                ME.counters(BRAWLER, CounterKind::PlusOne, 2),
                ME.tapped(PLAINS, 0),
                ME.can_activate(VILLAIN, false),
            ]),
        // {5}{R}, less the {2}{R} of a creature that entered this turn.
        Scenario::new("The second power-up ability of a turn is paid for")
            .interaction(&[BRAWLER, VILLAIN])
            .battlefield(
                P0,
                &[SPIRIT, BRAWLER, VILLAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
            )
            .actions(&[
                ME.activates(BRAWLER, 0),
                Resolve,
                ME.tapped(MOUNTAIN, 0),
                ME.activates(VILLAIN, 0),
                Resolve,
                ME.tapped(MOUNTAIN, 3),
                ME.counters(VILLAIN, CounterKind::PlusOne, 2),
            ]),
        // {4}{W}, less the {1}{W} of a creature that entered this turn.
        Scenario::new("An opponent pays for the first power-up ability of their turn")
            .interaction(&[BRAWLER])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SPIRIT])
            .battlefield(P1, &[BRAWLER, PLAINS, PLAINS, PLAINS])
            .actions(&[THEM.activates(BRAWLER, 0), Resolve, THEM.tapped(PLAINS, 3)]),
        Scenario::new("The first power-up ability costs mana in an opponent's turn")
            .interaction(&[BRAWLER])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SPIRIT, BRAWLER, PLAINS, PLAINS, PLAINS])
            .battlefield(P1, &[BRAWLER, PLAINS, PLAINS, PLAINS])
            .actions(&[
                THEM.passes(),
                ME.activates(BRAWLER, 0),
                stack(1),
                ME.tapped(PLAINS, 3),
            ]),
    ];
}
