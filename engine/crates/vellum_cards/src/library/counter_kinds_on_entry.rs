//! Counters that a permanent enters with because of the kinds of counter on another permanent
//! ([`vellum_card::Rewrite::WithEachCounterKindOn`]) or the keywords of cards discarded as it enters
//! ([`vellum_card::EntryAction::DiscardForCounters`]). Each is one of the replacement effects of the
//! entering, so an enters ability sees all of the counters ([CR 614.12a]): "that choice is made
//! before the permanent enters the battlefield."
//!
//! [CR 614.12a]: https://yawgatog.com/resources/magic-rules/#R61412a

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use crate::{names, props};

const BLUE: &str = names::BLUE_LOYAL_RAPTOR;
const REX: &str = names::INDOMINUS_REX_ALPHA;
const DINOSAUR: &str = names::FRENZIED_RAPTOR;
const NO_DINOSAUR: &str = names::RAGING_GOBLIN;
const MURDER: &str = names::MURDER;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
/// Flying, double strike, vigilance, trample and indestructible.
const FIVE_KEYWORDS: &str = names::ZETALPA_PRIMAL_DAWN;
/// Flying, vigilance and lifelink.
const THREE_KEYWORDS: &str = names::AERIAL_RESPONDER;
/// Deathtouch and lifelink.
const TWO_KEYWORDS: &str = names::GIFTED_AETHERBORN;
const VANILLA: &str = props::VANILLA.card;
/// The third player.
const OTHER: Player = Player(P2);

/// More cards than any scenario draws.
const TO_DRAW: &[&str] = &[SWAMP; 8];
const FOR_REX: &[&str] = &[SWAMP, SWAMP, FOREST, FOREST, FOREST];

/// Puts a reach counter on a creature.
const REACH: &str = names::SUDDEN_SPINNERETS;

/// Blue with several counters of one kind.
const MARKED: Permanent = Permanent::new(BLUE).counters(CounterKind::PlusOne, 3);

const BLUE_GIVES: &[Scenario] = &[
    Scenario::new("Another Dinosaur enters with one counter of each kind on Blue")
        .interaction(&[REACH])
        .permanents(P0, &[MARKED])
        .battlefield(P0, &[FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[DINOSAUR, REACH])
        .actions(&[
            ME.casts(REACH),
            Resolve,
            ME.casts(DINOSAUR),
            Resolve,
            ME.counters(DINOSAUR, CounterKind::PlusOne, 1),
            ME.counters(DINOSAUR, CounterKind::Reach, 1),
            ME.pt(DINOSAUR, 5, 3),
            ME.counters(BLUE, CounterKind::PlusOne, 3),
        ]),
    Scenario::new("A creature that is no Dinosaur gets no counter from Blue")
        .permanents(P0, &[MARKED])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[NO_DINOSAUR])
        .actions(&[
            ME.casts(NO_DINOSAUR),
            Resolve,
            ME.counters(NO_DINOSAUR, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Blue gives nothing to a Dinosaur of a player who doesn't control her")
        .seats(3)
        .permanents(P2, &[MARKED])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[DINOSAUR])
        .actions(&[
            ME.casts(DINOSAUR),
            Resolve,
            ME.counters(DINOSAUR, CounterKind::PlusOne, 0),
            OTHER.counters(BLUE, CounterKind::PlusOne, 3),
        ]),
    // The kinds are read as the Dinosaur enters, not as it was cast.
    Scenario::new("Blue gives nothing once she has left")
        .interaction(&[MURDER])
        .permanents(P0, &[MARKED])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[DINOSAUR])
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(DINOSAUR),
            THEM.casts(MURDER),
            Resolve,
            ME.controls(BLUE, 0),
            ME.counters(DINOSAUR, CounterKind::PlusOne, 0),
        ]),
];

const REX_DISCARDS: &[Scenario] = &[
    // Flying and vigilance are on both cards and give one counter each.
    Scenario::new("Indominus Rex enters with one counter for each keyword and draws for them")
        .battlefield(P0, FOR_REX)
        .hand(P0, &[REX, FIVE_KEYWORDS, THREE_KEYWORDS, VANILLA])
        .library(P0, TO_DRAW)
        .actions(&[
            ME.casts(REX),
            Resolve,
            ME.deciding(DecisionKind::ChooseUpTo, 4),
            ME.picks_up_to(FIVE_KEYWORDS),
            ME.picks_up_to(THREE_KEYWORDS),
            ME.done_picking(),
            // The trigger is not yet resolved, and the counters are all there.
            stack(1),
            ME.has(Zone::Graveyard, FIVE_KEYWORDS, 1),
            ME.has(Zone::Graveyard, THREE_KEYWORDS, 1),
            ME.counters(REX, CounterKind::Flying, 1),
            ME.counters(REX, CounterKind::DoubleStrike, 1),
            ME.counters(REX, CounterKind::Vigilance, 1),
            ME.counters(REX, CounterKind::Trample, 1),
            ME.counters(REX, CounterKind::Indestructible, 1),
            ME.counters(REX, CounterKind::Lifelink, 1),
            ME.counters(REX, CounterKind::Haste, 0),
            Resolve,
            ME.has_cards(Zone::Hand, 7),
        ]),
    Scenario::new("Indominus Rex may discard nothing and then draws nothing")
        .battlefield(P0, FOR_REX)
        .hand(P0, &[REX, THREE_KEYWORDS])
        .library(P0, TO_DRAW)
        .actions(&[
            ME.casts(REX),
            Resolve,
            ME.done_picking(),
            Resolve,
            ME.counters(REX, CounterKind::Flying, 0),
            ME.has(Zone::Hand, THREE_KEYWORDS, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("A card that Rest in Peace exiles still gives its keywords' counters")
        .interaction(&[names::REST_IN_PEACE])
        .battlefield(P0, FOR_REX)
        .battlefield(P1, &[names::REST_IN_PEACE])
        .hand(P0, &[REX, THREE_KEYWORDS, VANILLA])
        .library(P0, TO_DRAW)
        .actions(&[
            ME.casts(REX),
            Resolve,
            ME.picks_up_to(THREE_KEYWORDS),
            ME.done_picking(),
            ME.has(Zone::Exile, THREE_KEYWORDS, 1),
            ME.counters(REX, CounterKind::Flying, 1),
            ME.counters(REX, CounterKind::Lifelink, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 4),
        ]),
    // The card is read where the discard put it, and there it has no abilities.
    Scenario::new("A card that loses its abilities in the graveyard gives no counter")
        .interaction(&[names::YIXLID_JAILER])
        .battlefield(P0, FOR_REX)
        .battlefield(P1, &[names::YIXLID_JAILER])
        .hand(P0, &[REX, THREE_KEYWORDS, VANILLA])
        .library(P0, TO_DRAW)
        .actions(&[
            ME.casts(REX),
            Resolve,
            ME.picks_up_to(THREE_KEYWORDS),
            ME.done_picking(),
            ME.has(Zone::Graveyard, THREE_KEYWORDS, 1),
            ME.counters(REX, CounterKind::Flying, 0),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    // A ruling: "use the number of counters that were on it when it was last on the battlefield".
    Scenario::new("Indominus Rex that has died still draws for the counters it had")
        .interaction(&[MURDER])
        .battlefield(P0, FOR_REX)
        .hand(P0, &[REX, TWO_KEYWORDS, VANILLA])
        .library(P0, TO_DRAW)
        .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(REX),
            Resolve,
            ME.picks_up_to(TWO_KEYWORDS),
            ME.done_picking(),
            THEM.casts(MURDER),
            Resolve,
            ME.controls(REX, 0),
            ME.has_cards(Zone::Hand, 3),
        ]),
    // The copy has the discard and the draw of what it copies.
    Scenario::new("A copy of Indominus Rex discards for its own counters")
        .interaction(&[names::CLONE])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[REX])
        .hand(P0, &[names::CLONE, THREE_KEYWORDS, VANILLA])
        .library(P0, TO_DRAW)
        .actions(&[
            ME.casts(names::CLONE),
            Resolve,
            ME.picks_up_to(REX),
            ME.picks_up_to(THREE_KEYWORDS),
            ME.done_picking(),
            ME.counters(REX, CounterKind::Flying, 1),
            ME.counters(REX, CounterKind::Lifelink, 1),
            THEM.counters(REX, CounterKind::Flying, 0),
            Resolve,
            ME.has_cards(Zone::Hand, 4),
        ]),
    // Two replacement effects of one entering: each gives its own counters.
    Scenario::new("Indominus Rex enters with Blue's counters and those for its discard")
        .interaction(&[BLUE])
        .permanents(P0, &[Permanent::new(BLUE).counters(CounterKind::Flying, 2)])
        .battlefield(P0, FOR_REX)
        .hand(P0, &[REX, THREE_KEYWORDS, VANILLA])
        .library(P0, TO_DRAW)
        .actions(&[
            ME.casts(REX),
            Resolve,
            ME.picks_up_to(THREE_KEYWORDS),
            ME.done_picking(),
            ME.counters(REX, CounterKind::Flying, 2),
            ME.counters(REX, CounterKind::Vigilance, 1),
            ME.counters(REX, CounterKind::Lifelink, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 5),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(BLUE, BLUE_GIVES), (REX, REX_DISCARDS)];
