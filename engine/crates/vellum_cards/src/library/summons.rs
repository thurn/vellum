//! Summons, the Saga creatures: a Saga is sacrificed once its last chapter has left the stack
//! ([CR 715.4]), however it leaves.
//!
//! [CR 715.4]: https://yawgatog.com/resources/magic-rules/#R7154

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const ODIN: &str = names::SUMMON_PRIMAL_ODIN;
const PROGRESS: &str = names::STEADY_PROGRESS;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;

/// Proliferate during combat gives the attacking Summon its last lore counter. It stays an
/// attacker while chapter III is on the stack and is sacrificed once that has resolved.
const ATTACKS: Scenario =
    Scenario::new("A Summon attacks with its last chapter on the stack and is then sacrificed")
        .interaction(&[PROGRESS])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, ISLAND])
        .hand(P0, &[ODIN, PROGRESS])
        .library(P0, &[SWAMP; 6])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(ODIN),
            Resolve,
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ODIN),
            ME.casts(PROGRESS),
            Resolve,
            ME.picks_up_to(ODIN),
            stack(1),
            ME.attacking(ODIN, 1),
            Resolve,
            ME.has(Zone::Graveyard, ODIN, 1),
            ME.life(18),
            THEM.life(18),
        ]);

/// Stifle counters chapter III, so the Summon is sacrificed with its effect never done.
const COUNTERED: Scenario = Scenario::new("A Summon whose last chapter is countered is sacrificed")
    .interaction(&[names::STIFLE])
    .battlefield(P0, &[SWAMP; 6])
    .hand(P0, &[ODIN])
    .library(P0, &[SWAMP; 6])
    .library(P1, &[ISLAND; 6])
    .battlefield(P1, &[ISLAND])
    .hand(P1, &[names::STIFLE])
    .actions(&[
        ME.casts(ODIN),
        Resolve,
        advance_to(3, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(5, TurnStep::PrecombatMain),
        stack(1),
        ME.passes(),
        THEM.casts(names::STIFLE),
        stack(0),
        ME.has(Zone::Graveyard, ODIN, 1),
        ME.life(20),
        THEM.life(20),
    ]);

pub const SUMMONS: &[Scenario] = &[ATTACKS, COUNTERED];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ODIN, SUMMONS)];
