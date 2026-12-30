//! What triggers as mana from a permanent of some subtype pays for a spell or an ability
//! ([`vellum_card::ManaEvent::PaidFromSubtype`]), and the tokens of a kind created this turn
//! ([`vellum_card::Tally::CreatedMatching`]).

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use crate::names;
use crate::tokens::TREASURE_TOKEN;

const VAZI: &str = names::VAZI_KEEN_NEGOTIATOR;
const DRAGON: &str = names::RAPACIOUS_DRAGON;
const FODDER: &str = names::DRAGON_FODDER;
const BOLT: &str = names::LIGHTNING_BOLT;
const FORK: &str = names::FORK;
const BEARS: &str = names::GRIZZLY_BEARS;
const STONE: &str = names::MIND_STONE;
const EFFIGY: &str = names::SCORN_EFFIGY;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const TREASURE: Permanent = Permanent::token(TREASURE_TOKEN);

/// The other player's first main phase, with Vazi against `theirs`.
const fn against(title: &'static str, theirs: &'static [Permanent]) -> Scenario {
    Scenario::new(title)
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[VAZI])
        .library(P0, &[FOREST, FOREST, FOREST])
        .permanents(P1, theirs)
}

const VAZI_SCENARIOS: &[Scenario] = &[
    // Both Treasures were sacrificed before the spell became cast, and it is one payment.
    against(
        "Vazi triggers once for a spell paid for with two Treasures",
        &[TREASURE, TREASURE],
    )
    .hand(P1, &[BEARS])
    .actions(&[
        THEM.casts(BEARS),
        stack(2),
        Resolve,
        ME.counters(VAZI, CounterKind::PlusOne, 1),
        ME.has_cards(Zone::Hand, 1),
        Resolve,
        THEM.controls(BEARS, 1),
    ]),
    against(
        "Vazi ignores a spell paid for with other mana",
        &[TREASURE, Permanent::new(FOREST), Permanent::new(FOREST)],
    )
    .hand(P1, &[BEARS])
    .actions(&[
        THEM.casts(BEARS),
        stack(1),
        Resolve,
        THEM.controls(TREASURE_TOKEN, 1),
        ME.counters(VAZI, CounterKind::PlusOne, 0),
        ME.has_cards(Zone::Hand, 0),
    ]),
    // Mind Stone taps for its own cost, so the Treasure pays the {1}.
    against(
        "Vazi triggers for an ability paid for with a Treasure",
        &[Permanent::new(STONE), TREASURE],
    )
    .interaction(&[STONE])
    .library(P1, &[FOREST, FOREST])
    .actions(&[
        THEM.activates(STONE, 1),
        stack(2),
        Resolve,
        ME.counters(VAZI, CounterKind::PlusOne, 1),
        ME.has_cards(Zone::Hand, 1),
        Resolve,
        THEM.has_cards(Zone::Hand, 1),
    ]),
    // The Mountains pay for Lightning Bolt and half of Fork, and the Treasure for the rest. The
    // copy is put on the stack and never paid for (CR 707.10).
    against(
        "Vazi ignores a copy of a spell",
        &[Permanent::new(MOUNTAIN), Permanent::new(MOUNTAIN), TREASURE],
    )
    .interaction(&[BOLT, FORK])
    .hand(P1, &[BOLT, FORK])
    .actions(&[
        THEM.casts(BOLT),
        THEM.targets_player(ME),
        stack(1),
        THEM.casts(FORK),
        stack(3),
        Resolve,
        ME.counters(VAZI, CounterKind::PlusOne, 1),
        Resolve,
        THEM.targets_player(ME),
        stack(2),
        Resolve,
        Resolve,
        ME.life(14),
        ME.counters(VAZI, CounterKind::PlusOne, 1),
        ME.has_cards(Zone::Hand, 1),
    ]),
    // The Treasure tokens count though both were sacrificed, and the Goblin tokens don't.
    Scenario::new("Vazi counts only the Treasure tokens you created this turn")
        .interaction(&[DRAGON, FODDER])
        .battlefield(
            P0,
            &[VAZI, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[DRAGON, FODDER])
        .actions(&[
            ME.casts(DRAGON),
            Resolve,
            Resolve,
            ME.controls(TREASURE_TOKEN, 2),
            // Its own controller's payments are no opponent's.
            ME.casts(FODDER),
            stack(1),
            Resolve,
            ME.controls(TREASURE_TOKEN, 0),
            ME.activates(VAZI, 0),
            Resolve,
            THEM.controls(TREASURE_TOKEN, 2),
        ]),
    Scenario::new("Vazi creates nothing when you created no Treasure this turn")
        .battlefield(P0, &[VAZI])
        .actions(&[
            ME.activates(VAZI, 0),
            Resolve,
            THEM.controls(TREASURE_TOKEN, 0),
            ME.tapped(VAZI, 1),
        ]),
    Scenario::new("Vazi gives the Treasures to the opponent it targets of two")
        .seats(3)
        .interaction(&[DRAGON])
        .battlefield(
            P0,
            &[VAZI, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[DRAGON])
        .actions(&[
            ME.casts(DRAGON),
            Resolve,
            Resolve,
            ME.activates(VAZI, 0),
            ME.targets_player(Player(P2)),
            Resolve,
            Player(P1).controls(TREASURE_TOKEN, 0),
            Player(P2).controls(TREASURE_TOKEN, 2),
        ]),
    // Foretelling is a special action (CR 116.2h): nothing is cast or activated.
    against(
        "Vazi ignores a card foretold with Treasures",
        &[TREASURE, TREASURE],
    )
    .interaction(&[EFFIGY])
    .hand(P1, &[EFFIGY])
    .actions(&[
        THEM.activates(EFFIGY, 0),
        stack(0),
        THEM.controls(TREASURE_TOKEN, 0),
        THEM.has_cards(Zone::Exile, 1),
        ME.counters(VAZI, CounterKind::PlusOne, 0),
    ]),
];

/// This module's scenarios by the card that has the ability.
pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[(VAZI, VAZI_SCENARIOS)];
