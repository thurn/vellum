//! Cascade that a permanent gives the spells its controller casts
//! ([CR 702.85a](https://yawgatog.com/resources/magic-rules/#R70285a)).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

mod from_hand;
mod lands;
mod twice_from_hand;

const FIRST: &str = names::THE_FIRST_SLIVER;
/// {1}{G}, so its cascade finds a spell with mana value 1.
const MUSCLE: &str = names::MUSCLE_SLIVER;
/// {R}, so its cascade finds only a nonland card with mana value 0.
const STRIKING: &str = names::STRIKING_SLIVER;
/// {B}, a creature with changeling.
const CHANGELING: &str = names::CHANGELING_OUTCAST;
const ADELINE: &str = names::ADELINE_RESPLENDENT_CATHAR;
const URZA: &str = names::URZA_LORD_HIGH_ARTIFICER;
const REKI: &str = names::REKI_THE_HISTORY_OF_KAMIGAWA;
const BOLT: &str = names::LIGHTNING_BOLT;
const UNSUMMON: &str = names::UNSUMMON;
const COUNTER: &str = names::COUNTERSPELL;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const PLAINS: &str = names::PLAINS;

/// The First Sliver on the battlefield, two Forests, and Muscle Sliver to cast.
const fn with_first(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[MUSCLE, STRIKING])
        .battlefield(P0, &[FIRST, FOREST, FOREST])
        .hand(P0, &[MUSCLE])
}

pub const SCENARIOS: &[Scenario] = &[
    // The Sliver that cascade casts is a Sliver spell its controller casts too, so it cascades,
    // and finds nothing below mana value 1.
    with_first("Sliver spells have cascade while The First Sliver is on the battlefield")
        .library(P0, &[PLAINS, STRIKING, FOREST, ISLAND])
        .actions(&[
            ME.casts(MUSCLE),
            stack(2),
            Resolve,
            ME.has(Zone::Exile, STRIKING, 1),
            ME.chooses(DecisionKind::CastOffer, STRIKING),
            stack(3),
            Resolve,
            stack(2),
            ME.has_cards(Zone::Exile, 0),
            ME.has_cards(Zone::Library, 3),
            Resolve,
            ME.controls(STRIKING, 1),
            Resolve,
            ME.controls(MUSCLE, 1),
        ]),
    // A spell that is no Sliver has no cascade, and one with changeling is every creature type.
    Scenario::new("Only Sliver spells have cascade, a changeling among them")
        .interaction(&[BOLT, CHANGELING])
        .battlefield(P0, &[FIRST, MOUNTAIN, SWAMP])
        .hand(P0, &[BOLT, CHANGELING])
        .library(P0, &[PLAINS, ISLAND])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(17),
            ME.casts(CHANGELING),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(CHANGELING, 1),
        ]),
    Scenario::new("An opponent's Sliver spells have no cascade")
        .interaction(&[MUSCLE, STRIKING])
        .permanents(P0, &[Permanent::new(FIRST).tapped()])
        .library(P0, &[PLAINS, ISLAND])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[MUSCLE])
        .library(P1, &[STRIKING, PLAINS, ISLAND])
        .actions(&[
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(MUSCLE),
            stack(1),
            Resolve,
            THEM.controls(MUSCLE, 1),
        ]),
    Scenario::new("No opponent's Sliver spells have cascade in a game of three")
        .interaction(&[MUSCLE, STRIKING, ADELINE, URZA, REKI])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[ADELINE])
        .command_zone(P1, &[URZA])
        .command_zone(P2, &[REKI])
        .permanents(P0, &[Permanent::new(FIRST).tapped()])
        .library(P0, &[PLAINS, ISLAND])
        .library(P1, &[PLAINS, ISLAND])
        .battlefield(P2, &[FOREST, FOREST])
        .hand(P2, &[MUSCLE])
        .library(P2, &[STRIKING, PLAINS, ISLAND])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Player(P2).casts(MUSCLE),
            stack(1),
            Resolve,
            Player(P2).controls(MUSCLE, 1),
        ]),
    // On the stack The First Sliver gives nothing: it has its own cascade once, and the Sliver
    // that this casts has none ([CR 113.6](https://yawgatog.com/resources/magic-rules/#R1136)).
    Scenario::new("The First Sliver gives no spell cascade while it is a spell itself")
        .interaction(&[STRIKING])
        .battlefield(P0, &[PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST])
        .hand(P0, &[FIRST])
        .library(P0, &[STRIKING, FOREST])
        .actions(&[
            ME.casts(FIRST),
            stack(2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRIKING),
            stack(2),
            Resolve,
            ME.controls(STRIKING, 1),
            ME.controls(FIRST, 0),
            Resolve,
            ME.controls(FIRST, 1),
        ]),
    // The ability triggered as the spell was cast, and waits apart from what gave it.
    with_first("Granted cascade still resolves after The First Sliver leaves")
        .interaction(&[MUSCLE, STRIKING, UNSUMMON])
        .library(P0, &[STRIKING, FOREST])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(MUSCLE),
            stack(2),
            THEM.casts(UNSUMMON),
            Resolve,
            ME.has(Zone::Hand, FIRST, 1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, STRIKING),
            // Nothing gives Striking Sliver cascade any more.
            stack(2),
            Resolve,
            Resolve,
            ME.controls(STRIKING, 1),
            ME.controls(MUSCLE, 1),
        ]),
    // The mana value of the countered spell is read as it last was on the stack (CR 608.2h).
    with_first("Granted cascade still resolves after its spell is countered")
        .interaction(&[MUSCLE, BOLT])
        .library(P0, &[BOLT, FOREST])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .actions(&[
            ME.casts(MUSCLE),
            THEM.casts(COUNTER),
            Resolve,
            ME.has(Zone::Graveyard, MUSCLE, 1),
            stack(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
];

/// See [CR 702.85c](https://yawgatog.com/resources/magic-rules/#R70285c): "If a spell has multiple
/// instances of cascade, each triggers separately."
pub const TWICE: &[Scenario] = &[Scenario::new("A second The First Sliver cascades twice")
    .interaction(&[BOLT, UNSUMMON])
    .battlefield(P0, &[FIRST, PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST])
    .hand(P0, &[FIRST])
    .library(P0, &[BOLT, UNSUMMON, FOREST])
    .actions(&[
        ME.casts(FIRST),
        ME.chooses(DecisionKind::TriggerOrder, FIRST),
        stack(3),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, BOLT),
        ME.targets_player(THEM),
        Resolve,
        THEM.life(17),
        stack(2),
        Resolve,
        ME.has(Zone::Exile, UNSUMMON, 1),
        // The First Sliver on the battlefield is its only target.
        ME.chooses(DecisionKind::CastOffer, UNSUMMON),
        Resolve,
        ME.has(Zone::Hand, FIRST, 1),
        Resolve,
        ME.controls(FIRST, 1),
    ])];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FIRST, SCENARIOS),
    (FIRST, TWICE),
    (from_hand::WILDSEAR, from_hand::SCENARIOS),
    (lands::AVERNA, lands::SCENARIOS),
    (twice_from_hand::ZHULODOK, twice_from_hand::SCENARIOS),
];
