//! A cast paid for by a discard, and two targets controlled by different players.

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const CRUELCLAW: &str = names::THE_INFAMOUS_CRUELCLAW;
const RUN_AWAY: &str = names::RUN_AWAY_TOGETHER;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;

/// "You may cast that card by discarding a card rather than paying its mana cost", where the
/// card discarded is a land.
const CAST_BY_DISCARD: &[Scenario] = &[
    Scenario::new("The Infamous Cruelclaw offers no cast to a player with no card to discard")
        .interaction(&[BOLT])
        .battlefield(P0, &[CRUELCLAW])
        .library(P0, &[BOLT, names::SWAMP])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CRUELCLAW),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            stack(0),
            ME.has(Zone::Exile, BOLT, 1),
            THEM.life(17),
        ]),
    Scenario::new("The Infamous Cruelclaw casts the card it exiled by discarding a land")
        .interaction(&[BOLT])
        .battlefield(P0, &[CRUELCLAW])
        .hand(P0, &[names::FOREST])
        .library(P0, &[BOLT, names::SWAMP])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CRUELCLAW),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(17),
            stack(1),
            Resolve,
            ME.chooses(vellum_engine::DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            stack(1),
            ME.has(Zone::Graveyard, names::FOREST, 1),
            Resolve,
            THEM.life(14),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
];

/// "Two target creatures controlled by different players", one of each player's.
const RETURN_APART: &[Scenario] = &[
    // The ruling of 2024-07-26: a target that has left is compared by its last controller.
    Scenario::new("Run Away Together returns one creature after the other target has died")
        .interaction(&[BOLT])
        .hand(P0, &[RUN_AWAY])
        .battlefield(P0, &[BEARS, names::ISLAND, names::ISLAND])
        .battlefield(P1, &[SAMBAR, names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(RUN_AWAY),
            ME.targets(BEARS),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Hand, SAMBAR, 1),
        ]),
    Scenario::new("Run Away Together returns a creature of each player")
        .hand(P0, &[RUN_AWAY])
        .battlefield(P0, &[BEARS, names::ISLAND, names::ISLAND])
        .battlefield(P1, &[SAMBAR, THOPTER])
        .actions(&[
            ME.casts(RUN_AWAY),
            ME.targets(BEARS),
            ME.targets(SAMBAR),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Hand, SAMBAR, 1),
            THEM.controls(THOPTER, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(CRUELCLAW, CAST_BY_DISCARD), (RUN_AWAY, RETURN_APART)];
