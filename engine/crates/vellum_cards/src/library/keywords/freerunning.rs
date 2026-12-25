//! Scenarios for freerunning.
//!
//! [CR 702.173a](https://yawgatog.com/resources/magic-rules/#R702173a): "“Freerunning [cost]”
//! means “You may pay [cost] rather than pay this spell’s mana cost if a player was dealt combat
//! damage this turn by a creature that, at the time it dealt that damage, was an Assassin
//! creature or a commander under your control.”"

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const VISION: &str = names::EAGLE_VISION;
/// A 1/2 Human Assassin.
const VETERAN: &str = names::HOOKBLADE_VETERAN;
const BOLT: &str = names::LIGHTNING_BOLT;

/// "You may cast this spell for its freerunning cost if you dealt combat damage to a player this
/// turn with an Assassin or commander."
pub const AFTER_DAMAGE: &[Scenario] = &[
    // Eagle Vision's mana cost is {4}{U}, which the two Islands can't pay.
    Scenario::new("a spell is cast for its freerunning cost after the Assassin has died")
        .interaction(&[VETERAN, BOLT])
        .battlefield(
            P0,
            &[VETERAN, names::ISLAND, names::ISLAND, names::MOUNTAIN],
        )
        .hand(P0, &[VISION, BOLT])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VETERAN),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(19),
            ME.casts(BOLT),
            ME.targets(VETERAN),
            Resolve,
            ME.has(Zone::Graveyard, VETERAN, 1),
            Action::Cast {
                player: P0,
                card: VISION,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.has(Zone::Graveyard, VISION, 1),
            ME.has(Zone::Hand, names::ISLAND, 3),
            ME.tapped(names::ISLAND, 2),
        ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[(VISION, AFTER_DAMAGE)];
