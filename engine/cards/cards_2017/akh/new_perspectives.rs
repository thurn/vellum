// Generated from the card store by `just card header`: notes go below the end marker.
//! New Perspectives {5}{U}
//! Enchantment
//!
//! When this enchantment enters, draw three cards.
//! As long as you have seven or more cards in hand, you may pay {0} rather than pay cycling costs.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CARDS_IN_HAND: Objects = cards_in(Zone::Hand, &Players::You, Filter::Any);

pub static CARD: CardDef = Printed::NewPerspectives
    .abilities(&[
        when_enters(&draw(you(), 3)),
        Ability::rule_change(&RuleChange::ability_costs(
            Players::You,
            AbilityCost {
                sources: AbilitySources::Any,
                mana_abilities: false,
                less: 0,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::FreeCycling,
                targeting: None,
            },
        ))
        .only_if(&Condition::Compare(
            Amount::Count(&CARDS_IN_HAND),
            Comparison::AtLeast,
            Amount::Fixed(7),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;
    use crate::tokens::SHARK_TOKEN;

    const PERSPECTIVES: &str = Card::NewPerspectives;
    const WRAITH: &str = Card::StreetWraith;
    const TYPHOON: &str = Card::SharkTyphoon;
    const ISLAND: &str = Card::Island;
    /// Shark Typhoon's cycling ability.
    const CYCLING: u8 = 1;

    /// Street Wraith's "Cycling—Pay 2 life" with seven cards in hand. The choice of cost is answered
    /// with 0 for {0} and 1 for the printed cost.
    const fn wraith(title: &'static str, actions: &'static [Action]) -> Scenario {
        Scenario::new(title)
            .interaction(&[WRAITH])
            .battlefield(P0, &[PERSPECTIVES])
            .hand(
                P0,
                &[WRAITH, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
            )
            .actions(actions)
    }

    pub const SCENARIOS: &[Scenario] = &[
        wraith(
            "Seven cards in hand let a player cycle for nothing",
            &[
                ME.activates(WRAITH, 0),
                ME.chooses_number(0),
                Resolve,
                ME.life(20),
                ME.has(Zone::Graveyard, WRAITH, 1),
            ],
        ),
        wraith(
            "A player may pay the printed cycling cost instead",
            &[
                ME.activates(WRAITH, 0),
                ME.chooses_number(1),
                Resolve,
                ME.life(18),
                ME.has(Zone::Graveyard, WRAITH, 1),
            ],
        ),
        Scenario::new("Six cards in hand leave the printed cycling cost")
            .interaction(&[WRAITH])
            .battlefield(P0, &[PERSPECTIVES])
            .hand(P0, &[WRAITH, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
            .actions(&[ME.activates(WRAITH, 0), Resolve, ME.life(18)]),
        Scenario::new("An opponent pays the printed cycling cost")
            .interaction(&[WRAITH])
            .battlefield(P0, &[PERSPECTIVES])
            .hand(P0, &[ISLAND; 7])
            .hand(
                P1,
                &[WRAITH, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
            )
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.activates(WRAITH, 0),
                THEM.life(18),
            ]),
        // See CR 107.3b: X is 0 as {0} is paid, and there is no mana for a larger one.
        Scenario::new("A cycling cost with X is paid with {0} for an X of 0")
            .interaction(&[TYPHOON])
            .battlefield(P0, &[PERSPECTIVES])
            .hand(
                P0,
                &[TYPHOON, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
            )
            .actions(&[
                ME.activates(TYPHOON, CYCLING),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, TYPHOON, 1),
                ME.has_cards(Zone::Hand, 7),
            ]),
        // {0} would make X 0, so the whole {1}{1}{U} is paid.
        Scenario::new("A larger X is paid with the printed cycling cost")
            .interaction(&[TYPHOON])
            .battlefield(P0, &[PERSPECTIVES, ISLAND, ISLAND, ISLAND])
            .hand(
                P0,
                &[TYPHOON, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
            )
            .actions(&[
                ME.activates(TYPHOON, CYCLING),
                ME.x(1),
                Resolve,
                Resolve,
                ME.controls(SHARK_TOKEN, 1),
                ME.has(Zone::Graveyard, TYPHOON, 1),
            ]),
    ];
}
