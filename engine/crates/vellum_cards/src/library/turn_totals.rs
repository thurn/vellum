//! What a turn untaps, what dies together and what left the battlefield, each as a number: the
//! permanents untapped in the untap step (see [CR 502.3]), the total power of the creatures that
//! die at once (see [CR 603.10a]) and the creatures that left the battlefield this turn.
//!
//! [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
//! [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a

use vellum_engine::state::{CounterKind, Zone};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack, wins};

use crate::names;

/// A 2/2 with no abilities.
const BEARS: &str = names::BALDUVIAN_BEARS;
/// A 6/4 with no abilities.
const WURM: &str = names::CRAW_WURM;
/// A 1/1 with no abilities.
const MERFOLK: &str = names::MERFOLK_OF_THE_PEARL_TRIDENT;

const CALENDAR: &str = names::THE_MILLENNIUM_CALENDAR;
const TIME: CounterKind = CounterKind::Time;

/// The end of the opponent's turn, with P0's untap step next.
const fn before_my_untap_step(name: &'static str) -> Scenario {
    Scenario::new(name)
        .library(P0, &[names::ISLAND, names::ISLAND])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .at(2, P1, TurnStep::End)
}

const UNTAPPED: &[Scenario] = &[
    // See CR 502.4: the ability is "held until the next time a player would receive priority,
    // which is usually during the upkeep step".
    before_my_untap_step("three permanents untapping together put three counters in the upkeep")
        .permanents(
            P0,
            &[
                Permanent::new(CALENDAR).tapped(),
                Permanent::new(BEARS).tapped(),
                Permanent::new(names::ISLAND).tapped(),
                Permanent::new(names::ISLAND),
            ],
        )
        .permanents(P1, &[Permanent::new(WURM).tapped()])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.counters(CALENDAR, TIME, 3),
            THEM.tapped(WURM, 1),
        ]),
    before_my_untap_step("an untap step with nothing tapped puts no counters")
        .battlefield(P0, &[CALENDAR, BEARS, names::ISLAND])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(0),
            ME.counters(CALENDAR, TIME, 0),
        ]),
    // See CR 122.1d: "If a permanent with a stun counter on it would become untapped, instead
    // remove a stun counter from it."
    before_my_untap_step("a permanent whose stun counter comes off is not counted")
        .interaction(&[names::AMBLING_STORMSHELL])
        // A card in the game that uses stun counters, so that the game has their rule.
        .hand(P1, &[names::AMBLING_STORMSHELL])
        .permanents(
            P0,
            &[
                Permanent::new(CALENDAR),
                Permanent::new(BEARS)
                    .tapped()
                    .counters(CounterKind::Stun, 1),
                Permanent::new(names::ISLAND).tapped(),
            ],
        )
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            ME.tapped(BEARS, 1),
            stack(1),
            Resolve,
            ME.counters(CALENDAR, TIME, 1),
        ]),
    before_my_untap_step("a permanent its controller keeps tapped is not counted")
        .interaction(&[names::SPIRIT_SHIELD])
        .permanents(
            P0,
            &[
                Permanent::new(CALENDAR),
                Permanent::new(names::SPIRIT_SHIELD).tapped(),
                Permanent::new(names::ISLAND).tapped(),
                Permanent::new(names::ISLAND).tapped(),
            ],
        )
        .actions(&[
            ME.chooses(DecisionKind::ChooseUpTo, names::SPIRIT_SHIELD),
            advance_to(3, TurnStep::Upkeep),
            ME.tapped(names::SPIRIT_SHIELD, 1),
            stack(1),
            Resolve,
            ME.counters(CALENDAR, TIME, 2),
        ]),
    Scenario::new("your permanent that untaps in another player's untap step puts no counter")
        .interaction(&[names::BENDERS_WATERSKIN])
        .library(P0, &[names::ISLAND])
        .library(P1, &[names::ISLAND])
        .permanents(
            P0,
            &[
                Permanent::new(CALENDAR),
                Permanent::new(names::BENDERS_WATERSKIN).tapped(),
            ],
        )
        .at(1, P0, TurnStep::End)
        .actions(&[
            advance_to(2, TurnStep::Upkeep),
            ME.tapped(names::BENDERS_WATERSKIN, 0),
            stack(0),
            ME.counters(CALENDAR, TIME, 0),
        ]),
    // The library makes the game one of the large ones, whose counts go past 255. There are 250
    // counters, 500, then 503 as three permanents untap, then 1,006.
    Scenario::new("1,000 time counters sacrifice it and make an opponent lose 1,000 life")
        .library(P0, &[names::ISLAND; 130])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .permanents(
            P0,
            &[
                Permanent::new(CALENDAR).counters(TIME, 250),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
            ],
        )
        .life(P1, 999)
        .actions(&[
            ME.activates(CALENDAR, 1),
            Resolve,
            stack(0),
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            stack(0),
            ME.activates(CALENDAR, 1),
            Resolve,
            stack(1),
            THEM.life(999),
            Resolve,
            wins(ME),
        ]),
    Scenario::new("the 1,000 life is lost though the artifact is no longer there to sacrifice")
        .interaction(&[names::BOOMERANG, names::LIGHTNING_BOLT])
        .library(P0, &[names::ISLAND; 130])
        .library(P1, &[names::ISLAND, names::ISLAND])
        .permanents(
            P0,
            &[
                Permanent::new(CALENDAR).counters(TIME, 250),
                Permanent::new(names::ISLAND),
                Permanent::new(names::ISLAND),
                Permanent::new(names::MOUNTAIN),
            ],
        )
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::BOOMERANG])
        // With Lightning Bolt you may respond too, so every engine stops for you.
        .hand(P0, &[names::LIGHTNING_BOLT])
        .actions(&[
            ME.activates(CALENDAR, 1),
            Resolve,
            stack(0),
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            stack(0),
            ME.activates(CALENDAR, 1),
            Resolve,
            stack(1),
            ME.passes(),
            THEM.casts(names::BOOMERANG),
            THEM.targets(CALENDAR),
            Resolve,
            ME.has(Zone::Hand, CALENDAR, 1),
            stack(1),
            Resolve,
            wins(ME),
        ]),
];

const NEXUS: &str = names::THE_SKULLSPORE_NEXUS;
const DINOSAUR: &str = "Fungus Dinosaur Token";
const SOLDIER: &str = "Soldier Token";

/// P0 has Day of Judgment in hand, whose {2}{W}{W} the setup pays.
const fn day_of_judgment(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[names::DAY_OF_JUDGMENT])
        .hand(P0, &[names::DAY_OF_JUDGMENT])
}

const TOTALED: &[Scenario] = &[
    day_of_judgment("creatures that die together make one token with their total power")
        .permanents(
            P0,
            &[
                Permanent::new(NEXUS),
                Permanent::new(BEARS).counters(CounterKind::PlusOne, 1),
                Permanent::new(WURM),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
            ],
        )
        .battlefield(P1, &[WURM])
        .actions(&[
            ME.casts(names::DAY_OF_JUDGMENT),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(DINOSAUR, 1),
            ME.token_pt(DINOSAUR, 9, 9),
        ]),
    day_of_judgment("a negative power lowers the total")
        .interaction(&[names::DAY_OF_JUDGMENT, names::CHAR_RUMBLER])
        .battlefield(
            P0,
            &[
                NEXUS,
                WURM,
                names::CHAR_RUMBLER,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts(names::DAY_OF_JUDGMENT),
            Resolve,
            stack(1),
            Resolve,
            ME.token_pt(DINOSAUR, 5, 5),
        ]),
    // See CR 107.1b: "zero is used instead".
    day_of_judgment("a total below 0 makes a 0/0 token, which dies at once")
        .interaction(&[names::DAY_OF_JUDGMENT, names::CHAR_RUMBLER])
        .battlefield(
            P0,
            &[
                NEXUS,
                names::CHAR_RUMBLER,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts(names::DAY_OF_JUDGMENT),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.controls(DINOSAUR, 0),
        ]),
    day_of_judgment("a token and an opponent's creature that die make no token")
        .interaction(&[names::DAY_OF_JUDGMENT, names::RAISE_THE_ALARM])
        .hand(P0, &[names::DAY_OF_JUDGMENT, names::RAISE_THE_ALARM])
        .permanents(
            P0,
            &[
                Permanent::new(NEXUS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
            ],
        )
        .battlefield(P1, &[WURM])
        .actions(&[
            ME.casts(names::RAISE_THE_ALARM),
            Resolve,
            ME.controls(SOLDIER, 2),
            ME.casts(names::DAY_OF_JUDGMENT),
            Resolve,
            ME.controls(SOLDIER, 0),
            stack(0),
            ME.controls(DINOSAUR, 0),
        ]),
    Scenario::new("the greatest power among your creatures takes {6} off the cost")
        .battlefield(P0, &[WURM, BEARS, names::FOREST, names::FOREST])
        .hand(P0, &[NEXUS])
        .actions(&[ME.casts(NEXUS), Resolve, ME.controls(NEXUS, 1)]),
    Scenario::new("doubling a creature's power leaves its toughness")
        .battlefield(P0, &[NEXUS, WURM, names::FOREST, names::FOREST])
        .actions(&[ME.activates(NEXUS, 2), Resolve, ME.pt(WURM, 12, 4)]),
];

const FLANKER: &str = names::KUTZILS_FLANKER;
const COUNTERS: Pick = Pick::Number { n: 0 };

const LEFT: &[Scenario] = &[
    Scenario::new("creatures that died, were exiled and returned to hand are each counted")
        .interaction(&[
            names::LIGHTNING_BOLT,
            names::SWORDS_TO_PLOWSHARES,
            names::UNSUMMON,
            names::RAISE_THE_ALARM,
        ])
        .permanents(
            P0,
            &[
                Permanent::new(BEARS),
                Permanent::new(WURM),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::ISLAND),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
            ],
        )
        .hand(
            P0,
            &[
                names::LIGHTNING_BOLT,
                names::SWORDS_TO_PLOWSHARES,
                names::UNSUMMON,
                names::RAISE_THE_ALARM,
                FLANKER,
            ],
        )
        .actions(&[
            ME.casts(names::RAISE_THE_ALARM),
            Resolve,
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(SOLDIER),
            Resolve,
            ME.casts(names::UNSUMMON),
            ME.targets(BEARS),
            Resolve,
            ME.casts(names::SWORDS_TO_PLOWSHARES),
            ME.targets(WURM),
            Resolve,
            ME.casts(FLANKER),
            Resolve,
            ME.answers(DecisionKind::Mode, COUNTERS),
            Resolve,
            ME.counters(FLANKER, CounterKind::PlusOne, 3),
            ME.pt(FLANKER, 6, 4),
        ]),
    Scenario::new("a creature that left, returned and left again is counted twice")
        .interaction(&[names::EPHEMERATE, names::UNSUMMON])
        .battlefield(
            P0,
            &[
                BEARS,
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[names::EPHEMERATE, names::UNSUMMON, FLANKER])
        .actions(&[
            ME.casts(names::EPHEMERATE),
            Resolve,
            ME.casts(names::UNSUMMON),
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.casts(FLANKER),
            Resolve,
            ME.answers(DecisionKind::Mode, COUNTERS),
            Resolve,
            ME.counters(FLANKER, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("an opponent's creature and your artifact that left are not counted")
        .interaction(&[names::LIGHTNING_BOLT, names::DISENCHANT, names::MIND_STONE])
        .battlefield(
            P0,
            &[
                names::MIND_STONE,
                names::MOUNTAIN,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .battlefield(P1, &[MERFOLK])
        .hand(P0, &[names::LIGHTNING_BOLT, names::DISENCHANT, FLANKER])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(MERFOLK),
            Resolve,
            THEM.has(Zone::Graveyard, MERFOLK, 1),
            ME.casts(names::DISENCHANT),
            Resolve,
            ME.has(Zone::Graveyard, names::MIND_STONE, 1),
            ME.casts(FLANKER),
            Resolve,
            ME.answers(DecisionKind::Mode, COUNTERS),
            Resolve,
            ME.counters(FLANKER, CounterKind::PlusOne, 0),
            ME.pt(FLANKER, 3, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(CALENDAR, UNTAPPED), (NEXUS, TOTALED), (FLANKER, LEFT)];
