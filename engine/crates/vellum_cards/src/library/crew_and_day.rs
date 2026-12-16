//! Act triggers on crewing and on day and night ([`vellum_engine::card::TriggerEvent::Acts`]):
//! "whenever this creature crews a Vehicle" triggers as the creature is tapped to pay the
//! crew cost, so it resolves before the crew ability (see CR 702.122b); "whenever day becomes
//! night or night becomes day" triggers only on a change from one to the other, never as it
//! first becomes day (see CR 732.1a).

use vellum_card::TimeOfDay;
use vellum_engine::TurnStep;
use vellum_engine::state::Zone;
use vellum_scenario::{P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, it_is, stack};

use crate::names;

pub const FANATIC: &str = names::SPEEDWAY_FANATIC;
pub const SAGE: &str = names::FIRMAMENT_SAGE;

const COPTER: &str = names::SMUGGLERS_COPTER;
const CATHAR: &str = names::BRUTAL_CATHAR;

/// Speedway Fanatic crews Smuggler's Copter the turn the Copter was cast: the Fanatic's
/// trigger resolves first and gives the Copter haste, so it attacks that turn.
pub const CREW: &[Scenario] =
    &[
        Scenario::new(
            "Speedway Fanatic crews Smuggler's Copter, which attacks the turn it entered",
        )
        .interaction(&[COPTER])
        .battlefield(P0, &[FANATIC, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P0, &[COPTER])
        .actions(&[
            ME.casts(COPTER),
            Resolve,
            ME.activates(COPTER, 2),
            // The crew ability, and the Fanatic's trigger above it.
            stack(2),
            Resolve,
            ME.creature(COPTER, false),
            Resolve,
            ME.creature(COPTER, true),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COPTER),
            Resolve,
            ME.no(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(17),
        ]),
    ];

/// Firmament Sage makes it day as it enters, which draws nothing; the next turn, the turn of
/// a player who cast no spells makes it night, Brutal Cathar transforms and the Sage's
/// controller draws a card.
pub const DAY: &[Scenario] = &[
    Scenario::new("Firmament Sage makes it day as it enters and draws nothing for it")
        .battlefield(P0, &[names::ISLAND; 4])
        .hand(P0, &[SAGE])
        .actions(&[
            it_is(TimeOfDay::Neither),
            ME.casts(SAGE),
            Resolve,
            it_is(TimeOfDay::Day),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Night falling transforms Brutal Cathar and Firmament Sage draws a card")
        .interaction(&[CATHAR])
        .day()
        .battlefield(P0, &[SAGE, CATHAR])
        .library(P0, &[names::ISLAND, names::PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            it_is(TimeOfDay::Night),
            ME.controls("Moonrage Brute", 1),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            THEM.has_cards(Zone::Hand, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(FANATIC, CREW), (SAGE, DAY)];
