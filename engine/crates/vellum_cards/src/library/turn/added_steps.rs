//! Steps added after a phase ([`vellum_card::TurnEffect::AdditionalStepPhases`]).

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

pub const OBEKA: &str = names::OBEKA_SPLITTER_OF_SECONDS;
const ARENA: &str = names::PHYREXIAN_ARENA;

/// Two damage gives two upkeep steps after the combat phase, each in a beginning phase with no
/// untap or draw step ([CR 500.10]): "Any other steps that phase would normally have are
/// skipped". The upkeep ability triggers in each, and the turn goes on to its second main phase.
///
/// [CR 500.10]: https://yawgatog.com/resources/magic-rules/#R50010
pub const UPKEEPS_AFTER_COMBAT: &[Scenario] =
    &[
        Scenario::new("Obeka's 2 damage gives two more upkeeps and no untap or draw step")
            .interaction(&[ARENA])
            .battlefield(P0, &[OBEKA, ARENA])
            .library(P0, &[names::ISLAND; 5])
            .library(P1, &[names::ISLAND; 2])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(OBEKA),
                advance_to(1, TurnStep::CombatDamage),
                THEM.life(18),
                stack(1),
                Resolve,
                advance_to(1, TurnStep::Upkeep),
                stack(1),
                Resolve,
                ME.life(19),
                ME.has_cards(Zone::Hand, 1),
                ME.tapped(OBEKA, 1),
                advance_to(1, TurnStep::PostcombatMain),
                ME.life(18),
                ME.has_cards(Zone::Hand, 2),
                ME.tapped(OBEKA, 1),
                advance_to(2, TurnStep::Upkeep),
                ME.life(18),
            ]),
    ];
