//! Mana that a counterspell adds at its caster's next main phase, as much as was spent on the spell
//! it countered ([CR 603.7a]): "Delayed triggered abilities are created during the resolution of
//! spells or abilities". The number is settled as the spell resolves, from what the target last was
//! ([CR 608.2h]).
//!
//! [CR 603.7a]: https://yawgatog.com/resources/magic-rules/#R6037a
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_engine::card::ManaColor;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const SCULPT: &str = names::MANA_SCULPT;
const WIZARD: &str = names::FUGITIVE_WIZARD;
const TYRANT: &str = names::CARNAGE_TYRANT;
const SHOCK: &str = names::SHOCK;
const TWINCAST: &str = names::TWINCAST;
const ISLAND: &str = names::ISLAND;
const CREATURE: &str = props::VANILLA.card;
const INSTANT: &str = props::INSTANT.card;
const REMOVAL: &str = props::REMOVAL.card;
const MAIN: TurnStep = TurnStep::PrecombatMain;

/// The main phase, the Wizard, the spell and what was spent on it, each in a case of its own.
pub const SPENT_ON_THE_TARGET: &[Scenario] = &[
    Scenario::new("On an opponent's turn the mana waits, though the Wizard has left")
        .interaction(&[WIZARD])
        .at(2, P1, MAIN)
        .battlefield(P0, &[WIZARD, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SCULPT])
        .library(P0, &[ISLAND; 2])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[CREATURE, REMOVAL])
        .actions(&[
            THEM.casts(CREATURE),
            THEM.passes(),
            ME.casts(SCULPT),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            THEM.casts(REMOVAL),
            ME.controls(WIZARD, 0),
            advance_to(2, TurnStep::PostcombatMain),
            stack(0),
            advance_to(3, MAIN),
            stack(1),
            Resolve,
            ME.mana(ManaColor::Colorless, 2),
        ]),
    Scenario::new("On the caster's turn the mana comes in the second main phase, once")
        .interaction(&[WIZARD])
        .battlefield(P0, &[WIZARD, ISLAND, ISLAND, ISLAND, names::PLAINS])
        .hand(P0, &[props::ARTIFACT.card, SCULPT])
        .library(P0, &[ISLAND; 2])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[INSTANT])
        .actions(&[
            ME.casts(props::ARTIFACT.card),
            ME.passes(),
            THEM.casts(INSTANT),
            ME.casts(SCULPT),
            ME.targets(INSTANT),
            Resolve,
            Resolve,
            ME.mana(ManaColor::Colorless, 0),
            ME.passes(),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            stack(1),
            Resolve,
            ME.mana(ManaColor::Colorless, 2),
            advance_to(3, MAIN),
            stack(0),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("Without a Wizard of the caster's own the spell is only countered")
        .interaction(&[WIZARD])
        .at(2, P1, MAIN)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SCULPT])
        .library(P0, &[ISLAND; 2])
        .battlefield(P1, &[WIZARD, ISLAND, ISLAND])
        .hand(P1, &[CREATURE])
        .actions(&[
            THEM.casts(CREATURE),
            ME.casts(SCULPT),
            THEM.has(Zone::Graveyard, CREATURE, 1),
            THEM.done_attacking(),
            advance_to(3, MAIN),
            stack(0),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    // "If the target is legal but not countered ... you'll still add mana."
    Scenario::new("A spell that can't be countered still gives the mana spent on it")
        .interaction(&[WIZARD, TYRANT])
        .at(2, P1, MAIN)
        .battlefield(P0, &[WIZARD, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SCULPT])
        .library(P0, &[ISLAND; 2])
        .battlefield(P1, &[names::FOREST; 6])
        .hand(P1, &[TYRANT])
        .actions(&[
            THEM.casts(TYRANT),
            ME.casts(SCULPT),
            Resolve,
            THEM.controls(TYRANT, 1),
            advance_to(3, MAIN),
            stack(1),
            Resolve,
            ME.mana(ManaColor::Colorless, 6),
        ]),
    // "If the target spell is an illegal target when Mana Sculpt tries to resolve, it won't
    // resolve and none of its effects will happen."
    Scenario::new("A target countered in response leaves no mana for later")
        .interaction(&[WIZARD])
        .at(2, P1, MAIN)
        .battlefield(P0, &[WIZARD, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[SCULPT, INSTANT])
        .library(P0, &[ISLAND; 2])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[CREATURE])
        .actions(&[
            THEM.casts(CREATURE),
            ME.casts(SCULPT),
            ME.casts(INSTANT),
            ME.targets(CREATURE),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
            advance_to(3, MAIN),
            ME.has(Zone::Graveyard, SCULPT, 1),
            stack(0),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    // A copy was never cast, so nothing was spent on it (see CR 707.10). The Shock itself is
    // returned to hand first, which leaves its copy as the only spell to target.
    Scenario::new("A copy of a spell gives no mana")
        .interaction(&[WIZARD, SHOCK, TWINCAST])
        .at(2, P1, MAIN)
        .battlefield(
            P0,
            &[
                WIZARD, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[TWINCAST, REMOVAL, SCULPT])
        .library(P0, &[ISLAND; 2])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[SHOCK])
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            ME.casts(TWINCAST),
            Resolve,
            ME.targets_player(THEM),
            ME.casts(REMOVAL),
            Resolve,
            THEM.has(Zone::Hand, SHOCK, 1),
            THEM.passes(),
            ME.casts(SCULPT),
            advance_to(3, MAIN),
            ME.life(20),
            THEM.life(20),
            stack(1),
            Resolve,
            ME.mana(ManaColor::Colorless, 0),
        ]),
];
