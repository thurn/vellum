//! Scenarios for an ability that has a target for each counter its permanent entered with
//! ([`vellum_card::TriggerEvent::EntersCounting`]), and for the loyalty abilities of the two
//! planeswalkers printed beside it: two "up to one" targets that may be one permanent, a creature
//! card and a land card taken from the same revealed cards, and an emblem given to an opponent
//! ([CR 114.2]).
//!
//! [CR 114.2]: https://yawgatog.com/resources/magic-rules/#R1142

use vellum_card::{CounterKind, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const FIELD: &str = names::QUARANTINE_FIELD;
const KIORA: &str = names::KIORA_MASTER_OF_THE_DEPTHS;
const NIXILIS: &str = names::OB_NIXILIS_REIGNITED;
const SEEKERS: &str = names::REALM_SEEKERS;

const DISENCHANT: &str = names::DISENCHANT;
const HEXMAGE: &str = names::VAMPIRE_HEXMAGE;
const DOUBLING_SEASON: &str = names::DOUBLING_SEASON;
const MUTAVAULT: &str = names::MUTAVAULT;
const TEMPLE_BELL: &str = names::TEMPLE_BELL;
const UNSUMMON: &str = names::UNSUMMON;
/// A vanilla 2/2.
const BEARS: &str = names::GRIZZLY_BEARS;
/// A vanilla 3/3.
const GIANT: &str = names::HILL_GIANT;
/// A 0/8 with defender.
const WALL: &str = names::WALL_OF_STONE;
const ARTIFACT: &str = props::ARTIFACT.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const OCTOPUS: &str = "Octopus Token";
const EMBLEM: &str = "Ob Nixilis Reignited Emblem";

const FOR_TWO: Scenario = Scenario::setup()
    .battlefield(P0, &[PLAINS; 6])
    .battlefield(P1, &[BEARS, GIANT, ARTIFACT])
    .hand(P0, &[FIELD]);

const TARGETS_COUNTED: &[Scenario] = &[
    // "For each isolation counter on it, exile up to one target": distinct permanents, which the
    // removal of the enchantment returns together.
    FOR_TWO
        .titled("Quarantine Field exiles a permanent for each counter until it leaves")
        .interaction(&[DISENCHANT])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[FIELD, DISENCHANT])
        .actions(&[
            ME.casts(FIELD),
            ME.x(2),
            Resolve,
            ME.counters(FIELD, CounterKind::Isolation, 2),
            ME.target_count(2),
            ME.targets(BEARS),
            ME.targets(ARTIFACT),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, ARTIFACT, 1),
            THEM.controls(GIANT, 1),
            ME.casts(DISENCHANT),
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.controls(ARTIFACT, 1),
        ]),
    FOR_TWO
        .titled("Quarantine Field may exile fewer permanents than it has counters")
        .actions(&[
            ME.casts(FIELD),
            ME.x(2),
            Resolve,
            ME.target_count(1),
            ME.targets(GIANT),
            Resolve,
            THEM.has(Zone::Exile, GIANT, 1),
            THEM.controls(BEARS, 1),
            THEM.controls(ARTIFACT, 1),
        ]),
    FOR_TWO
        .titled("Quarantine Field with no counters exiles nothing")
        .actions(&[
            ME.casts(FIELD),
            ME.x(0),
            Resolve,
            ME.counters(FIELD, CounterKind::Isolation, 0),
            Resolve,
            ME.controls(FIELD, 1),
            THEM.controls(BEARS, 1),
            THEM.controls(GIANT, 1),
            THEM.controls(ARTIFACT, 1),
        ]),
    // The number of counters decides, and not X.
    FOR_TWO
        .titled("Doubling Season gives Quarantine Field a target for each added counter")
        .interaction(&[DOUBLING_SEASON])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, DOUBLING_SEASON])
        .actions(&[
            ME.casts(FIELD),
            ME.x(1),
            Resolve,
            ME.counters(FIELD, CounterKind::Isolation, 2),
            ME.target_count(2),
            ME.targets(BEARS),
            ME.targets(GIANT),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, GIANT, 1),
        ]),
    // The card's ruling: "Once the targets are chosen, the number of targets the ability has is
    // locked in."
    FOR_TWO
        .titled("Counters removed in response save no target of Quarantine Field")
        .interaction(&[HEXMAGE])
        .battlefield(P1, &[BEARS, GIANT, HEXMAGE])
        .actions(&[
            ME.casts(FIELD),
            ME.x(2),
            Resolve,
            ME.target_count(2),
            ME.targets(BEARS),
            ME.targets(GIANT),
            THEM.activates(HEXMAGE, 0),
            THEM.targets(FIELD),
            Resolve,
            ME.counters(FIELD, CounterKind::Isolation, 0),
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, GIANT, 1),
        ]),
    // CR 608.2b: "Illegal targets, if any, won't be affected".
    FOR_TWO
        .titled("Quarantine Field exiles the target that is left when the other has gone")
        .interaction(&[UNSUMMON])
        .battlefield(P1, &[BEARS, GIANT, ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(FIELD),
            ME.x(2),
            Resolve,
            ME.target_count(2),
            ME.targets(BEARS),
            THEM.casts(UNSUMMON),
            THEM.targets(BEARS),
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Exile, GIANT, 1),
        ]),
    // The card's ruling: "no permanents will be exiled."
    FOR_TWO
        .titled("Quarantine Field destroyed before its ability resolves exiles nothing")
        .interaction(&[DISENCHANT])
        .battlefield(P1, &[BEARS, GIANT, PLAINS, PLAINS])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            ME.casts(FIELD),
            ME.x(2),
            Resolve,
            ME.target_count(2),
            ME.targets(BEARS),
            THEM.casts(DISENCHANT),
            Resolve,
            stack(0),
            THEM.controls(BEARS, 1),
            THEM.controls(GIANT, 1),
        ]),
    POD.titled("Quarantine Field exiles permanents of two opponents and returns each to its owner")
        .interaction(&[ADELINE, URZA, REKI, DISENCHANT])
        .battlefield(P0, &[PLAINS; 8])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[GIANT])
        .hand(P0, &[FIELD, DISENCHANT])
        .actions(&[
            ME.casts(FIELD),
            ME.x(2),
            Resolve,
            ME.target_count(2),
            ME.targets(BEARS),
            Resolve,
            Player(P1).has(Zone::Exile, BEARS, 1),
            Player(P2).has(Zone::Exile, GIANT, 1),
            ME.casts(DISENCHANT),
            Resolve,
            Player(P1).controls(BEARS, 1),
            Player(P2).controls(GIANT, 1),
        ]),
];

const DEPTHS: &[Scenario] = &[
    Scenario::new("Kiora untaps a creature and a land")
        .permanents(
            P0,
            &[
                Permanent::new(KIORA),
                Permanent::new(BEARS).tapped(),
                Permanent::new(FOREST).tapped(),
            ],
        )
        .actions(&[
            ME.activates(KIORA, 0),
            ME.target_count(1),
            ME.target_count(1),
            Resolve,
            ME.tapped(BEARS, 0),
            ME.tapped(FOREST, 0),
            ME.has_loyalty(KIORA, 5),
        ]),
    // CR 115.3: "the same object or player can be chosen once for each instance of the word".
    Scenario::new("Kiora untaps one land that is a creature with both targets")
        .interaction(&[MUTAVAULT])
        .permanents(
            P0,
            &[
                Permanent::new(KIORA),
                Permanent::new(MUTAVAULT).tapped(),
                Permanent::new(FOREST),
            ],
        )
        .actions(&[
            ME.activates(MUTAVAULT, 1),
            Resolve,
            ME.creature(MUTAVAULT, true),
            ME.tapped(MUTAVAULT, 1),
            ME.activates(KIORA, 0),
            ME.target_count(1),
            ME.target_count(1),
            ME.targets(MUTAVAULT),
            Resolve,
            ME.tapped(MUTAVAULT, 0),
            ME.has_loyalty(KIORA, 5),
        ]),
    // The card's ruling: "You can activate Kiora's first ability with no targets just to put a
    // loyalty counter on her."
    Scenario::new("Kiora gains loyalty with no targets")
        .permanents(
            P0,
            &[Permanent::new(KIORA), Permanent::new(FOREST).tapped()],
        )
        .actions(&[
            ME.activates(KIORA, 0),
            ME.target_count(0),
            Resolve,
            ME.has_loyalty(KIORA, 5),
            ME.tapped(FOREST, 1),
        ]),
    Scenario::new("Kiora takes a creature card and a land card")
        .battlefield(P0, &[KIORA])
        .library(P0, &[BEARS, FOREST, ARTIFACT, GIANT, ISLAND])
        .actions(&[
            ME.activates(KIORA, 1),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.yes(),
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Hand, FOREST, 1),
            ME.has(Zone::Graveyard, ARTIFACT, 1),
            ME.has(Zone::Graveyard, GIANT, 1),
            ME.has_cards(Zone::Library, 1),
        ]),
    // The emblem is there before the tokens enter (the card's ruling), and its abilities resolve
    // after Kiora has gone.
    Scenario::new("Kiora's emblem has each of the three Octopuses fight")
        .permanents(
            P0,
            &[Permanent::new(KIORA).counters(CounterKind::Loyalty, 8)],
        )
        .battlefield(P1, &[WALL, GIANT])
        .actions(&[
            ME.activates(KIORA, 2),
            Resolve,
            ME.controls(OCTOPUS, 3),
            ME.has(Zone::Graveyard, KIORA, 1),
            ME.targets(WALL),
            ME.targets(GIANT),
            ME.targets(GIANT),
            stack(3),
            Resolve,
            ME.no(),
            THEM.controls(GIANT, 1),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Graveyard, GIANT, 1),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Graveyard, WALL, 1),
            ME.controls(OCTOPUS, 3),
        ]),
];

const REIGNITED: &[Scenario] = &[
    Scenario::new("Ob Nixilis's emblem costs the opponent who has it life for every draw")
        .interaction(&[TEMPLE_BELL])
        .permanents(
            P0,
            &[
                Permanent::new(NIXILIS).counters(CounterKind::Loyalty, 8),
                Permanent::new(TEMPLE_BELL),
            ],
        )
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(NIXILIS, 2),
            Resolve,
            ME.has(Zone::Graveyard, NIXILIS, 1),
            ME.activates(TEMPLE_BELL, 0),
            Resolve,
            THEM.chooses(DecisionKind::TriggerOrder, EMBLEM),
            Resolve,
            Resolve,
            THEM.life(16),
            ME.life(20),
        ]),
    POD.titled("Ob Nixilis's emblem counts the draws of a third player")
        .interaction(&[ADELINE, URZA, REKI, TEMPLE_BELL])
        .permanents(
            P0,
            &[
                Permanent::new(NIXILIS).counters(CounterKind::Loyalty, 8),
                Permanent::new(TEMPLE_BELL),
            ],
        )
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .library(P2, &[ISLAND; 3])
        .actions(&[
            ME.activates(NIXILIS, 2),
            ME.targets_player(THEM),
            Resolve,
            ME.activates(TEMPLE_BELL, 0),
            Resolve,
            THEM.chooses(DecisionKind::TriggerOrder, EMBLEM),
            THEM.chooses(DecisionKind::TriggerOrder, EMBLEM),
            Resolve,
            Resolve,
            Resolve,
            ME.life(40),
            Player(P1).life(34),
            Player(P2).life(40),
        ]),
];

const ALL_HANDS: &[Scenario] = &[
    Scenario::new("Realm Seekers enters with counters equal to cards in all players' hands")
        .battlefield(P0, &[FOREST; 6])
        .hand(P0, &[SEEKERS, FOREST, FOREST])
        .hand(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SEEKERS),
            Resolve,
            ME.controls(SEEKERS, 1),
            ME.counters(SEEKERS, CounterKind::PlusOne, 5),
        ]),
    Scenario::new("Realm Seekers enters with no counters and dies when all hands are empty")
        .battlefield(P0, &[FOREST; 6])
        .hand(P0, &[SEEKERS])
        .actions(&[
            ME.casts(SEEKERS),
            Resolve,
            ME.controls(SEEKERS, 0),
            ME.has(Zone::Graveyard, SEEKERS, 1),
        ]),
];

pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FIELD, TARGETS_COUNTED),
    (KIORA, DEPTHS),
    (NIXILIS, REIGNITED),
    (SEEKERS, ALL_HANDS),
];
