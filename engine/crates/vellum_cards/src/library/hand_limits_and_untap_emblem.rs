//! A maximum hand size that follows a count, and an emblem that limits how many permanents each
//! opponent untaps.

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use crate::names;

const OIL: &str = names::MIDNIGHT_OIL;
const DOVIN: &str = names::DOVIN_BAAN;
const BEARS: &str = names::GRIZZLY_BEARS;
const ELVES: &str = names::ELVISH_MYSTIC;
const SORCERER: &str = names::PRODIGAL_SORCERER;
const ISLAND: &str = names::ISLAND;
const COVE: &str = names::TRANQUIL_COVE;
const CLIFFS: &str = names::SWIFTWATER_CLIFFS;

const THIRD: Player = Player(Seat::P2);
const NINE_ISLANDS: &[&str] = &[ISLAND; 9];

const fn castable(player: Player, card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: player.seat(),
        card,
        zone: Zone::Hand,
        available,
    })
}

/// "Your maximum hand size is equal to the number of hour counters on this enchantment." The
/// active player discards down to it in cleanup ([CR 514.1]), and each card discarded triggers
/// the life loss.
///
/// [CR 514.1]: https://yawgatog.com/resources/magic-rules/#R5141
const OIL_SCENARIOS: &[Scenario] = &[
    Scenario::new("seven hour counters keep seven cards, and each discard costs a life")
        .at(1, P0, TurnStep::End)
        .permanents(P0, &[Permanent::new(OIL).counters(CounterKind::Hour, 7)])
        .hand(P0, NINE_ISLANDS)
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            ME.has_cards(Zone::Hand, 7),
            ME.life(18),
        ]),
    Scenario::new("one hour counter keeps one card")
        .at(1, P0, TurnStep::End)
        .permanents(P0, &[Permanent::new(OIL).counters(CounterKind::Hour, 1)])
        .hand(P0, &[ISLAND; 3])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            ME.has_cards(Zone::Hand, 1),
            ME.life(18),
        ]),
    Scenario::new("no hour counters leave an empty hand")
        .at(1, P0, TurnStep::End)
        .permanents(P0, &[Permanent::new(OIL)])
        .hand(P0, &[ISLAND; 2])
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            ME.has_cards(Zone::Hand, 0),
            ME.life(18),
        ]),
    Scenario::new("the draw step draws an additional card and removes two hour counters")
        .at(3, P0, TurnStep::Upkeep)
        .permanents(P0, &[Permanent::new(OIL).counters(CounterKind::Hour, 7)])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.has_cards(Zone::Hand, 2),
            ME.counters(OIL, CounterKind::Hour, 5),
        ]),
    Scenario::new("the draw step removes the last hour counter and still draws")
        .at(3, P0, TurnStep::Upkeep)
        .permanents(P0, &[Permanent::new(OIL).counters(CounterKind::Hour, 1)])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.has_cards(Zone::Hand, 2),
            ME.counters(OIL, CounterKind::Hour, 0),
        ]),
    Scenario::new("destroying the enchantment ends its hand size")
        .interaction(&[names::DISENCHANT])
        .permanents(P0, &[Permanent::new(OIL).counters(CounterKind::Hour, 1)])
        .battlefield(P0, &[names::PLAINS, names::PLAINS])
        .hand(
            P0,
            &[
                names::DISENCHANT,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .actions(&[
            ME.casts(names::DISENCHANT),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            ME.has_cards(Zone::Hand, 7),
            ME.life(20),
        ]),
];

const LOADED: &[Permanent] = &[Permanent::new(DOVIN).counters(CounterKind::Loyalty, 7)];
const THREE_TAPPED: &[Permanent] = &[
    Permanent::new(BEARS).tapped(),
    Permanent::new(ELVES).tapped(),
    Permanent::new(ISLAND).tapped(),
];

const DOVIN_SCENARIOS: &[Scenario] = &[
    Scenario::new("the first ability can be activated with no target")
        .permanents(
            P0,
            &[Permanent::new(DOVIN).counters(CounterKind::Loyalty, 3)],
        )
        .actions(&[
            ME.activates(DOVIN, 0),
            Resolve,
            ME.counters(DOVIN, CounterKind::Loyalty, 4),
        ]),
    Scenario::new("the first ability bars activated and mana abilities until your next turn")
        .interaction(&[ELVES, names::GIANT_GROWTH])
        .permanents(
            P0,
            &[Permanent::new(DOVIN).counters(CounterKind::Loyalty, 3)],
        )
        .battlefield(P1, &[ELVES])
        .hand(P1, &[names::GIANT_GROWTH])
        .actions(&[
            ME.activates(DOVIN, 0),
            ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
            Resolve,
            THEM.pt(ELVES, -2, 1),
            ME.passes(),
            castable(THEM, names::GIANT_GROWTH, false),
        ]),
    Scenario::new("the barred creature stays barred under a new controller")
        .interaction(&[SORCERER, names::ACT_OF_TREASON])
        .permanents(
            P0,
            &[Permanent::new(DOVIN).counters(CounterKind::Loyalty, 3)],
        )
        .battlefield(P0, &[SORCERER])
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[names::ACT_OF_TREASON])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(DOVIN, 0),
            ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
            Resolve,
            ME.passes(),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(names::ACT_OF_TREASON),
            Resolve,
            THEM.controls(SORCERER, 1),
            THEM.can_activate(SORCERER, false),
        ]),
    Scenario::new("each opponent chooses two of their own permanents under the emblem")
        .interaction(&[ELVES])
        .seats(3)
        .permanents(P0, LOADED)
        .permanents(P1, THREE_TAPPED)
        .permanents(P2, THREE_TAPPED)
        .library(P1, &[ISLAND; 3])
        .library(P2, &[ISLAND; 3])
        .actions(&[
            ME.activates(DOVIN, 2),
            Resolve,
            advance_to(1, TurnStep::End),
            ME.passes(),
            THEM.picks_up_to(BEARS),
            THEM.picks_up_to(ISLAND),
            THEM.tapped(ELVES, 1),
            THEM.tapped(BEARS, 0),
            THEM.tapped(ISLAND, 0),
            THIRD.tapped(ELVES, 1),
            THEM.passes(),
            THEM.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(2, TurnStep::End),
            THEM.passes(),
            THIRD.picks_up_to(ELVES),
            THIRD.picks_up_to(ISLAND),
            THIRD.tapped(BEARS, 1),
            THIRD.tapped(ELVES, 0),
        ]),
    Scenario::new("the emblem asks nothing of an opponent with two tapped permanents")
        .permanents(P0, LOADED)
        .permanents(
            P1,
            &[
                Permanent::new(BEARS).tapped(),
                Permanent::new(ISLAND).tapped(),
            ],
        )
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(DOVIN, 2),
            Resolve,
            advance_to(2, TurnStep::Upkeep),
            THEM.tapped(BEARS, 0),
            THEM.tapped(ISLAND, 0),
        ]),
    Scenario::new("the emblem and a nonbasic land limit still untap two permanents")
        .interaction(&[names::WINTER_MOON, COVE, CLIFFS])
        .permanents(P0, LOADED)
        .battlefield(P0, &[names::WINTER_MOON])
        .permanents(
            P1,
            &[
                Permanent::new(COVE).tapped(),
                Permanent::new(CLIFFS).tapped(),
                Permanent::new(BEARS).tapped(),
            ],
        )
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(DOVIN, 2),
            Resolve,
            advance_to(1, TurnStep::End),
            ME.passes(),
            THEM.picks_up_to(COVE),
            THEM.tapped(COVE, 0),
            THEM.tapped(CLIFFS, 1),
            THEM.tapped(BEARS, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(OIL, OIL_SCENARIOS), (DOVIN, DOVIN_SCENARIOS)];
