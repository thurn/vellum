//! Costs that tokens and creatures pay: "Tap two untapped tokens you control" and "you may tap
//! an untapped creature you control rather than pay that mana".

use crate::{names, props};
use vellum_engine::Zone;
use vellum_engine::card::{Colors, ManaColor};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

const BAYLEN: &str = names::BAYLEN_THE_HAYMAKER;
const EPIC: &str = names::HEIRLOOM_EPIC;
const RABBIT: &str = "Rabbit Token";
/// Its tokens are Rabbits, and a token is in a game only through a card that creates it.
const MAKER: &str = names::HOP_TO_IT;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;

/// Two untapped tokens are tapped for one mana of any color, without using the stack
/// ([CR 605.3b](https://yawgatog.com/resources/magic-rules/#R6053b)).
pub const TWO_TOKENS: &[Scenario] = &[Scenario::new("Baylen taps two tokens for one mana")
    .interaction(&[MAKER])
    .permanents(
        P0,
        &[
            Permanent::new(BAYLEN),
            Permanent::token(RABBIT),
            Permanent::token(RABBIT),
        ],
    )
    .graveyard(P0, &[MAKER])
    // Something to cast, so that the player keeps priority and the mana.
    .hand(P0, &[props::COLORLESS_CREATURE.card])
    .actions(&[
        ME.activates(BAYLEN, 0),
        ME.chooses_color(Colors::GREEN),
        stack(0),
        ME.tapped(RABBIT, 2),
        ME.mana(ManaColor::Green, 1),
    ])];

/// Three untapped tokens are tapped to draw a card.
pub const THREE_TOKENS: &[Scenario] = &[Scenario::new("Baylen taps three tokens to draw a card")
    .interaction(&[MAKER])
    .permanents(
        P0,
        &[
            Permanent::new(BAYLEN),
            Permanent::token(RABBIT),
            Permanent::token(RABBIT),
            Permanent::token(RABBIT),
        ],
    )
    .graveyard(P0, &[MAKER])
    .library(P0, &[names::ISLAND, names::ISLAND])
    .actions(&[
        ME.activates(BAYLEN, 1),
        ME.tapped(RABBIT, 3),
        Resolve,
        ME.has_cards(Zone::Hand, 1),
    ])];

/// Four untapped tokens are tapped for three +1/+1 counters and trample: the 7/6 Baylen assigns
/// lethal damage to its 2/1 blocker and the other 6 to the player.
pub const FOUR_TOKENS: &[Scenario] =
    &[
        Scenario::new("Baylen taps four tokens to grow and trample over a blocker")
            .interaction(&[MAKER])
            .permanents(
                P0,
                &[
                    Permanent::new(BAYLEN),
                    Permanent::token(RABBIT),
                    Permanent::token(RABBIT),
                    Permanent::token(RABBIT),
                    Permanent::token(RABBIT),
                ],
            )
            .permanents(P1, &[Permanent::new(props::VANILLA.card)])
            .graveyard(P0, &[MAKER])
            .library(P0, &[names::ISLAND])
            .library(P1, &[names::ISLAND])
            .actions(&[
                ME.activates(BAYLEN, 2),
                ME.tapped(RABBIT, 4),
                Resolve,
                ME.counters(BAYLEN, CounterKind::PlusOne, 3),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BAYLEN),
                THEM.chooses(DecisionKind::Blocker, props::VANILLA.card),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(14),
            ]),
    ];

/// "For each mana in this ability's activation cost, you may tap an untapped creature you control
/// rather than pay that mana": two creatures and two Forests pay {4}.
pub const CREATURES_PAY: &[Scenario] =
    &[
        Scenario::new("two creatures and two lands pay for Heirloom Epic's ability")
            .battlefield(P0, &[EPIC, names::FOREST, names::FOREST, BEARS, WOLF])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.activates(EPIC, 0),
                ME.chooses(DecisionKind::ManaPayment, BEARS),
                // The Watchwolf is then the one way left to pay what the two Forests cannot.
                ME.tapped(EPIC, 1),
                ME.tapped(BEARS, 1),
                ME.tapped(WOLF, 1),
                ME.tapped(names::FOREST, 2),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BAYLEN, TWO_TOKENS),
    (BAYLEN, THREE_TOKENS),
    (BAYLEN, FOUR_TOKENS),
    (EPIC, CREATURES_PAY),
];
