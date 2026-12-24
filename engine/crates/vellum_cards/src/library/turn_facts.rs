//! Facts of the turn that a card asks about: the creatures an opponent controlled that were
//! exiled, the opponents who lost life, and an ability that may be activated only once.

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const VREN: &str = names::VREN_THE_RELENTLESS;
const GEV: &str = names::GEV_SCALED_SCORCH;
const SHUCKER: &str = names::THOUGHT_SHUCKER;
const WRATH: &str = names::DAY_OF_JUDGMENT;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const RAT: &str = "Rat Token";

/// "If a creature an opponent controls would die, exile it instead", even as Vren is destroyed
/// with it, and "the number of creatures that were exiled under your opponents' control this
/// turn".
const EXILED: &[Scenario] = &[
    Scenario::new("Vren exiles a creature destroyed at the same time as Vren")
        .interaction(&[WRATH])
        .battlefield(
            P0,
            &[
                VREN,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[WRATH])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(WRATH),
            Resolve,
            ME.has(Zone::Graveyard, VREN, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            advance_to(1, TurnStep::End),
            stack(0),
        ]),
    Scenario::new("Vren makes a Rat for each creature of an opponent exiled this turn")
        .interaction(&[BOLT])
        .battlefield(P0, &[VREN, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .battlefield(P1, &[BEARS, THOPTER])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            ME.casts(BOLT),
            ME.targets(THOPTER),
            Resolve,
            THEM.has(Zone::Exile, THOPTER, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            stack(1),
            Resolve,
            ME.controls(RAT, 2),
            ME.token_pt(RAT, 3, 3),
        ]),
];

/// "Other creatures you control enter with an additional +1/+1 counter on them for each
/// opponent who lost life this turn."
const LOST_LIFE: &[Scenario] =
    &[
        Scenario::new("Gev gives a creature a counter for the opponent who lost life")
            .interaction(&[BOLT])
            .battlefield(P0, &[GEV, names::MOUNTAIN, names::FOREST, names::FOREST])
            .hand(P0, &[BOLT, BEARS])
            .actions(&[
                ME.casts(BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.casts(BEARS),
                Resolve,
                ME.pt(BEARS, 3, 3),
            ]),
    ];

/// "Activate only if there are seven or more cards in your graveyard and only once."
const ONCE: &[Scenario] =
    &[
        Scenario::new("Thought Shucker grows and draws with seven cards in the graveyard")
            .battlefield(
                P0,
                &[
                    SHUCKER,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                    names::ISLAND,
                ],
            )
            .graveyard(P0, &[names::SWAMP; 7])
            .library(P0, &[names::SWAMP; 4])
            .actions(&[
                ME.can_activate(SHUCKER, true),
                ME.activates(SHUCKER, 0),
                Resolve,
                ME.pt(SHUCKER, 2, 4),
                ME.has_cards(Zone::Hand, 1),
                ME.can_activate(SHUCKER, false),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(VREN, EXILED), (GEV, LOST_LIFE), (SHUCKER, ONCE)];
