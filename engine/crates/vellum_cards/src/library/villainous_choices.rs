//! Facing a villainous choice, and a mode chosen at random unless a condition lets its controller
//! choose.
//!
//! As [CR 701.55b] says, "While facing a villainous choice, a player may choose an option that is
//! illegal or impossible. In that case, they perform as much of the action as is possible."
//!
//! [CR 701.55b]: https://yawgatog.com/resources/magic-rules/#R70155b

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::{names, props};

const DAMOCLES: &str = names::DAMOCLES_BASE_SWORD_OF_KANG;
const VALEYARD: &str = names::THE_VALEYARD;
const MARY: &str = names::TYPHOID_MARY_FRACTURED;
const MONGREL: &str = names::WILD_MONGREL;
const PILOT: &str = names::COLOSSAL_DREADMAW;
const BEARS: &str = props::GREEN_CREATURE.card;

const fn options(player: Player, n: u64) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n })
}

/// Damocles Base, Sword of Kang hits player 1, whose choice comes next.
const HIT: [Action; 6] = [
    ME.activates(DAMOCLES, 1),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(DAMOCLES),
    advance_to(1, TurnStep::CombatDamage),
];

const DAMOCLES_SCENARIOS: &[Scenario] = &[
    Scenario::new("the damaged player chooses to sacrifice a nontoken creature")
        .interaction(&[PILOT])
        .battlefield(P0, &[DAMOCLES, PILOT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            HIT[4],
            HIT[5],
            Resolve,
            THEM.deciding(DecisionKind::Mode, 2),
            options(THEM, 0),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(15),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("the damaged player chooses which of two creatures to sacrifice")
        .interaction(&[PILOT])
        .battlefield(P0, &[DAMOCLES, PILOT])
        .battlefield(P1, &[BEARS, props::VANILLA.card])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            HIT[4],
            HIT[5],
            Resolve,
            options(THEM, 0),
            THEM.deciding(DecisionKind::ChooseObject, 2),
            THEM.picks(props::VANILLA.card),
            THEM.has(Zone::Graveyard, props::VANILLA.card, 1),
            THEM.controls(BEARS, 1),
            THEM.life(15),
            stack(0),
        ]),
    Scenario::new(
        "the damaged player keeps the creature, loses 2 life and lets two cards be drawn",
    )
    .interaction(&[PILOT])
    .battlefield(P0, &[DAMOCLES, PILOT])
    .library(P0, &[names::ISLAND, names::SWAMP, names::PLAINS])
    .battlefield(P1, &[BEARS])
    .actions(&[
        HIT[0],
        HIT[1],
        HIT[2],
        HIT[3],
        HIT[4],
        HIT[5],
        Resolve,
        options(THEM, 1),
        THEM.controls(BEARS, 1),
        THEM.life(13),
        ME.has_cards(Zone::Hand, 2),
    ]),
    Scenario::new("a player with no creature may choose to sacrifice one, and nothing happens")
        .interaction(&[PILOT])
        .battlefield(P0, &[DAMOCLES, PILOT])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            HIT[4],
            HIT[5],
            Resolve,
            THEM.deciding(DecisionKind::Mode, 2),
            options(THEM, 0),
            THEM.life(15),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("the damaged player still chooses after the Vehicle returns to hand")
        .interaction(&[PILOT, names::UNSUMMON])
        .battlefield(P0, &[DAMOCLES, PILOT])
        .battlefield(P1, &[names::ISLAND, BEARS])
        .hand(P1, &[names::UNSUMMON])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            THEM.passes(),
            HIT[4],
            HIT[5],
            ME.passes(),
            THEM.casts(names::UNSUMMON),
            THEM.targets(DAMOCLES),
            Resolve,
            THEM.deciding(DecisionKind::Mode, 2),
            options(THEM, 0),
            ME.has(Zone::Hand, DAMOCLES, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(0),
        ]),
    POD.titled("only the damaged one of two opponents faces the villainous choice")
        .interaction(&[ADELINE, URZA, REKI, PILOT])
        .battlefield(P0, &[DAMOCLES, PILOT])
        .library(P0, &[names::ISLAND, names::SWAMP, names::PLAINS])
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .battlefield(P2, &[names::GRIZZLY_BEARS])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            HIT[4],
            attacks(Player(P0), Player(P2)),
            HIT[5],
            Resolve,
            options(Player(P2), 1),
            Player(P0).has_cards(Zone::Hand, 2),
            Player(P1).life(40),
            Player(P2).life(33),
            stack(0),
        ]),
];

/// "If an opponent would face a villainous choice, they face that choice an additional time." The
/// Valeyard crews Damocles Base ([CR 701.55c]): "the entire process described in rule 701.55a is
/// performed for that player the appropriate number of times one at a time."
///
/// [CR 701.55c]: https://yawgatog.com/resources/magic-rules/#R70155c
const VALEYARD_SCENARIOS: &[Scenario] = &[
    Scenario::new("an opponent of The Valeyard's controller chooses a different option each time")
        .interaction(&[DAMOCLES])
        .battlefield(P0, &[DAMOCLES, VALEYARD])
        .library(P0, &[names::ISLAND, names::SWAMP, names::PLAINS])
        .battlefield(P1, &[BEARS])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            HIT[4],
            HIT[5],
            Resolve,
            options(THEM, 0),
            THEM.deciding(DecisionKind::Mode, 2),
            options(THEM, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(13),
            ME.has_cards(Zone::Hand, 2),
            stack(0),
        ]),
    Scenario::new("the second sacrifice of a player with one creature does nothing")
        .interaction(&[DAMOCLES])
        .battlefield(P0, &[DAMOCLES, VALEYARD])
        .battlefield(P1, &[BEARS])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            HIT[4],
            HIT[5],
            Resolve,
            options(THEM, 0),
            options(THEM, 0),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.life(15),
            ME.has_cards(Zone::Hand, 0),
            stack(0),
        ]),
    Scenario::new("the controller of The Valeyard faces a villainous choice once")
        .interaction(&[DAMOCLES, PILOT])
        .battlefield(P0, &[DAMOCLES, PILOT])
        .library(P0, &[names::ISLAND, names::SWAMP, names::PLAINS])
        .battlefield(P1, &[VALEYARD])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            HIT[4],
            HIT[5],
            Resolve,
            options(THEM, 1),
            THEM.life(13),
            ME.has_cards(Zone::Hand, 2),
            stack(0),
        ]),
    POD.titled("the damaged one of two opponents of The Valeyard's controller chooses twice")
        .interaction(&[ADELINE, URZA, REKI, DAMOCLES])
        .battlefield(P0, &[DAMOCLES, VALEYARD])
        .library(P0, &[names::ISLAND; 5])
        .battlefield(P1, &[names::GRIZZLY_BEARS])
        .battlefield(P2, &[names::GRIZZLY_BEARS])
        .actions(&[
            HIT[0],
            HIT[1],
            HIT[2],
            HIT[3],
            HIT[4],
            attacks(Player(P0), Player(P2)),
            HIT[5],
            Resolve,
            options(Player(P2), 1),
            options(Player(P2), 1),
            Player(P0).has_cards(Zone::Hand, 4),
            Player(P1).life(40),
            Player(P2).life(31),
            stack(0),
        ]),
];

/// "If you discarded a card this turn, you choose one instead."
const MARY_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("after a discard its controller chooses the mode of Typhoid Mary, Fractured")
            .interaction(&[MONGREL])
            .battlefield(P0, &[MARY, MONGREL])
            .hand(P0, &[names::FOREST])
            .actions(&[
                ME.activates(MONGREL, 0),
                ME.chooses_color(vellum_card::Colors::BLACK),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MARY),
                ME.done_attacking(),
                ME.deciding(DecisionKind::Mode, 3),
                options(ME, 2),
                Resolve,
                THEM.life(18),
                ME.life(22),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DAMOCLES, DAMOCLES_SCENARIOS),
    (VALEYARD, VALEYARD_SCENARIOS),
    (MARY, MARY_SCENARIOS),
];
