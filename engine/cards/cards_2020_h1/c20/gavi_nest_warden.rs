// Generated from the card store by `just card header`: notes go below the end marker.
//! Gavi, Nest Warden {2}{U}{R}{W}
//! Legendary Creature — Human Shaman, 2/5
//!
//! You may pay {0} rather than pay the cycling cost of the first card you cycle each turn.
//! Whenever you draw your second card each turn, create a 2/2 red and white Dinosaur Cat creature
//! token.
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

static DINOSAUR_CAT: CardDef = Token::DinosaurCatToken.card();

pub static CARD: CardDef = Printed::GaviNestWarden
    .abilities(&[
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
        .only_if(&Condition::NO_CARD_CYCLED),
        Ability::triggered(&Trigger::draws_nth(Players::You, 2)).effect(&create_tokens(
            you(),
            &DINOSAUR_CAT,
            1,
        )),
    ])
    .card()
    .creating(&[&DINOSAUR_CAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const GAVI: &str = Card::GaviNestWarden;
    const TACTICS: &str = Card::IntimidationTactics;
    const HEALER: &str = Card::DrannithHealer;
    const WRAITH: &str = Card::StreetWraith;
    const FLAGSHIP: &str = Card::ValorsFlagship;
    const DINOSAUR_CAT_TOKEN: &str = "Dinosaur Cat Token";
    const ISLAND: &str = Card::Island;
    const CYCLING: u8 = 1;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The first card cycled each turn costs {0} and the second its own cost")
            .interaction(&[TACTICS, WRAITH])
            .battlefield(P0, &[GAVI])
            .hand(P0, &[TACTICS, TACTICS, WRAITH])
            .library(P0, &[ISLAND; 4])
            .actions(&[
                ME.activates(TACTICS, CYCLING),
                ME.has(Zone::Graveyard, TACTICS, 1),
                Resolve,
                ME.can_activate(TACTICS, false),
            ]),
        Scenario::new("Cycling a land for free leaves the next cycling cost unchanged")
            .interaction(&[Card::RemoteIsle, TACTICS])
            .battlefield(P0, &[GAVI, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[Card::RemoteIsle, TACTICS])
            .library(P0, &[ISLAND; 4])
            .actions(&[
                ME.activates(Card::RemoteIsle, 2),
                ME.tapped(ISLAND, 0),
                Resolve,
                ME.activates(TACTICS, CYCLING),
                ME.tapped(ISLAND, 3),
                Resolve,
                Resolve,
                ME.controls(DINOSAUR_CAT_TOKEN, 1),
            ]),
        Scenario::new("Paying for a positive X instead of cycling for free")
            .interaction(&[FLAGSHIP])
            .battlefield(
                P0,
                &[GAVI, Card::Plains, Card::Plains, Card::Plains, Card::Plains],
            )
            .hand(P0, &[FLAGSHIP])
            .library(P0, &[ISLAND; 4])
            .actions(&[
                ME.activates(FLAGSHIP, CYCLING),
                ME.x(1),
                ME.tapped(Card::Plains, 4),
                Resolve,
                ME.has(Zone::Hand, ISLAND, 0),
                Resolve,
                ME.has(Zone::Hand, ISLAND, 1),
            ]),
        Scenario::new("A card cycled for its printed cost was the first of the turn")
            .interaction(&[WRAITH, TACTICS])
            .battlefield(P0, &[GAVI])
            .hand(P0, &[WRAITH, WRAITH, TACTICS])
            .library(P0, &[ISLAND; 4])
            .actions(&[
                ME.activates(WRAITH, 0),
                ME.chooses_number(1),
                ME.life(18),
                Resolve,
                ME.can_activate(TACTICS, false),
            ]),
        Scenario::new("Gavi lets no opponent cycle for nothing")
            .interaction(&[TACTICS, WRAITH])
            .battlefield(P0, &[GAVI])
            .hand(P1, &[TACTICS, WRAITH])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.can_activate(TACTICS, false),
            ]),
        Scenario::new("The first card of an opponent's turn costs {0} too")
            .interaction(&[TACTICS])
            .battlefield(P0, &[GAVI])
            .hand(P0, &[TACTICS, TACTICS])
            .library(P0, &[ISLAND; 4])
            .library(P1, &[ISLAND; 4])
            .actions(&[
                ME.activates(TACTICS, CYCLING),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                // Nobody can respond, so it resolves at once.
                ME.activates(TACTICS, CYCLING),
                ME.has(Zone::Graveyard, TACTICS, 2),
            ]),
        Scenario::new("A card cycled before Gavi arrived was the first of the turn")
            .interaction(&[HEALER, TACTICS, WRAITH])
            .battlefield(
                P0,
                &[
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    ISLAND,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[GAVI, HEALER, TACTICS, WRAITH])
            .library(P0, &[ISLAND; 4])
            .actions(&[
                ME.activates(HEALER, CYCLING),
                Resolve,
                ME.casts(GAVI),
                Resolve,
                ME.controls(GAVI, 1),
                ME.can_activate(TACTICS, false),
            ]),
        // See CR 107.3b: X is 0 as {0} is paid, and there is no mana for a larger one.
        Scenario::new("A cycling cost with X is paid with {0} for an X of 0")
            .interaction(&[FLAGSHIP])
            .battlefield(P0, &[GAVI])
            .hand(P0, &[FLAGSHIP])
            .library(P0, &[ISLAND; 4])
            .actions(&[
                ME.activates(FLAGSHIP, CYCLING),
                Resolve,
                Resolve,
                ME.has(Zone::Graveyard, FLAGSHIP, 1),
            ]),
        Scenario::new("The second card drawn each turn makes a Dinosaur Cat and the third none")
            .interaction(&[WRAITH])
            .battlefield(P0, &[GAVI])
            .hand(P0, &[WRAITH, WRAITH, WRAITH])
            .library(P0, &[ISLAND; 6])
            .actions(&[
                ME.activates(WRAITH, 0),
                ME.chooses_number(0),
                Resolve,
                stack(0),
                ME.activates(WRAITH, 0),
                Resolve,
                Resolve,
                ME.controls(DINOSAUR_CAT_TOKEN, 1),
                ME.activates(WRAITH, 0),
                Resolve,
                stack(0),
                ME.life(16),
            ]),
    ];
}
