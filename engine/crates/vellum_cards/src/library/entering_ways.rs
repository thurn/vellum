//! Clauses that say how a permanent enters ([CR 614.12]): "Some replacement effects modify how
//! a permanent enters the battlefield."
//!
//! [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412

use vellum_engine::TurnStep;
use vellum_engine::card::Subtype;
use vellum_engine::state::{CounterKind, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BEARS: &str = props::GREEN_CREATURE.card;
const BREACHER: &str = names::LUXKNIGHT_BREACHER;
const FUTURE: &str = names::BIOENGINEERED_FUTURE;
const DYADRINE: &str = names::DYADRINE_SYNTHESIS_AMALGAM;
const XU_IFIT: &str = names::XU_IFIT_OSTEOHARMONIST;
const MEDITATION: &str = names::MOONLIT_MEDITATION;
const INQUISITOR: &str = names::LIGHTSTALL_INQUISITOR;
const VISIONARY: &str = names::ELVISH_VISIONARY;
const CLONE: &str = names::CLEVER_IMPERSONATOR;
const RUFFIAN: &str = names::TAVERN_RUFFIAN;
const RAISE: &str = names::RAISE_THE_ALARM;
const SELLSWORD: &str = names::CALLOUS_SELL_SWORD;
const BOLT: &str = names::LIGHTNING_BOLT;
const SAMBAR: &str = props::VANILLA.card;
const CROWN: &str = names::MIRRORMIND_CROWN;
const DIVINER: &str = names::TWILIGHT_DIVINER;
const PAST: &str = names::RAISE_THE_PAST;
const CRAWLER: &str = names::GRAVECRAWLER;

/// One scenario or two for each clause, in the order of the cards above.
pub const ENTERING_WAYS: &[Scenario] = &[
    Scenario::new("Luxknight Breacher counts each other creature and artifact once")
        .hand(P0, &[BREACHER])
        .battlefield(
            P0,
            &[
                BEARS,
                names::ORNITHOPTER,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BREACHER),
            Resolve,
            ME.counters(BREACHER, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("Bioengineered Future gives a creature a counter for each land that entered")
        .hand(P0, &[names::FOREST, BEARS])
        .battlefield(P0, &[FUTURE, names::FOREST])
        .actions(&[
            ME.plays(names::FOREST),
            ME.casts(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Dyadrine enters with a counter for each mana spent")
        .hand(P0, &[DYADRINE])
        .battlefield(P0, &[names::FOREST, names::PLAINS, names::FOREST])
        .actions(&[
            ME.casts(DYADRINE),
            ME.x(1),
            Resolve,
            ME.counters(DYADRINE, CounterKind::PlusOne, 3),
        ]),
    Scenario::new("Dyadrine removes two counters to draw and make a Robot")
        .permanents(
            P0,
            &[
                Permanent::new(DYADRINE).counters(CounterKind::PlusOne, 1),
                Permanent::new(BEARS).counters(CounterKind::PlusOne, 1),
                Permanent::new(names::ORNITHOPTER).counters(CounterKind::PlusOne, 1),
            ],
        )
        .actions(&[
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.picks(names::ORNITHOPTER),
            ME.counters(BEARS, CounterKind::PlusOne, 0),
            ME.counters(names::ORNITHOPTER, CounterKind::PlusOne, 0),
            ME.counters(DYADRINE, CounterKind::PlusOne, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Xu-Ifit returns a Skeleton whose enters ability never happens")
        .permanents(P0, &[Permanent::new(XU_IFIT)])
        .interaction(&[VISIONARY])
        .graveyard(P0, &[VISIONARY])
        .actions(&[
            ME.activates(XU_IFIT, 0),
            Resolve,
            stack(0),
            ME.has_subtype(VISIONARY, Subtype::Skeleton, true),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Moonlit Meditation makes copies the first time each turn")
        .interaction(&[RAISE])
        .hand(P0, &[MEDITATION, RAISE, RAISE])
        .battlefield(
            P0,
            &[
                BEARS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts(MEDITATION),
            Resolve,
            ME.casts(RAISE),
            Resolve,
            ME.yes(),
            ME.controls(BEARS, 3),
            ME.casts(RAISE),
            Resolve,
            ME.controls(BEARS, 3),
        ]),
    Scenario::new("Declining Moonlit Meditation uses up the first time")
        .interaction(&[RAISE])
        .hand(P0, &[MEDITATION, RAISE, RAISE])
        .battlefield(
            P0,
            &[
                BEARS,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts(MEDITATION),
            Resolve,
            ME.casts(RAISE),
            Resolve,
            ME.no(),
            ME.controls(BEARS, 1),
            ME.casts(RAISE),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("A land played from Lightstall Inquisitor's exile enters tapped")
        .hand(P0, &[INQUISITOR])
        .battlefield(P0, &[names::PLAINS])
        .hand(P1, &[names::FOREST, BEARS])
        .actions(&[
            ME.casts(INQUISITOR),
            Resolve,
            Resolve,
            THEM.picks(names::FOREST),
            THEM.has(Zone::Exile, names::FOREST, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.plays(names::FOREST),
            THEM.tapped(names::FOREST, 1),
        ]),
];

/// Cases where an enter clause meets another card's way of entering.
pub const ENTERING_MEETS: &[Scenario] = &[
    Scenario::new("A clone of Dyadrine counts the mana spent on the clone")
        .hand(P0, &[CLONE])
        .battlefield(
            P0,
            &[names::ISLAND, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .permanents(
            P1,
            &[Permanent::new(DYADRINE).counters(CounterKind::PlusOne, 1)],
        )
        .interaction(&[CLONE])
        .actions(&[
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(DYADRINE),
            ME.counters(DYADRINE, CounterKind::PlusOne, 4),
        ]),
    Scenario::new("Xu-Ifit returns a daybound creature front face up at night")
        .night()
        .permanents(P0, &[Permanent::new(XU_IFIT)])
        .graveyard(P0, &[RUFFIAN])
        .interaction(&[RUFFIAN])
        .actions(&[ME.activates(XU_IFIT, 0), Resolve, ME.pt(RUFFIAN, 2, 5)]),
];

/// "A +1/+1 counter on it for each creature that died under your control this turn": tokens
/// count, another player's creatures do not ([CR 700.4](https://yawgatog.com/resources/magic-rules/#R7004)).
pub const DIED: &[Scenario] = &[
    Scenario::new("Callous Sell-Sword counts your creature and your token that died")
        .interaction(&[RAISE, BOLT])
        .hand(P0, &[RAISE, BOLT, BOLT, BOLT, SELLSWORD])
        .battlefield(
            P0,
            &[
                SAMBAR,
                names::PLAINS,
                names::PLAINS,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(RAISE),
            Resolve,
            ME.casts(BOLT),
            ME.targets("Soldier Token"),
            Resolve,
            ME.casts(BOLT),
            ME.targets(SAMBAR),
            Resolve,
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.casts(SELLSWORD),
            Resolve,
            ME.counters(SELLSWORD, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("Callous Sell-Sword gets no counter for an opponent's creature that died")
        .interaction(&[BOLT])
        .hand(P0, &[BOLT, SELLSWORD])
        .battlefield(P0, &[names::MOUNTAIN, names::SWAMP, names::SWAMP])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.casts(SELLSWORD),
            Resolve,
            ME.counters(SELLSWORD, CounterKind::PlusOne, 0),
            ME.pt(SELLSWORD, 2, 2),
        ]),
];

/// "The first time you would create one or more tokens each turn" of an Equipment, and "a copy of
/// one of them" of the creatures that came from a graveyard together.
pub const OFFERED_COPIES: &[Scenario] = &[
    Scenario::new("Mirrormind Crown makes copies the first time each turn")
        .interaction(&[RAISE])
        .hand(P0, &[RAISE, RAISE])
        .battlefield(
            P0,
            &[
                CROWN,
                BEARS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.activates(CROWN, 1),
            Resolve,
            ME.casts(RAISE),
            Resolve,
            ME.yes(),
            ME.controls(BEARS, 3),
            ME.casts(RAISE),
            Resolve,
            ME.controls(BEARS, 3),
        ]),
    Scenario::new("Mirrormind Crown attached to nothing leaves the tokens as they are")
        .interaction(&[RAISE])
        .hand(P0, &[RAISE])
        .battlefield(P0, &[CROWN, BEARS, names::PLAINS, names::PLAINS])
        .actions(&[ME.casts(RAISE), Resolve, ME.controls(BEARS, 1)]),
    Scenario::new("Twilight Diviner copies one of two creatures that return together")
        .interaction(&[PAST])
        .hand(P0, &[PAST])
        .permanents(P0, &[Permanent::new(DIVINER)])
        .battlefield(
            P0,
            &[names::PLAINS, names::PLAINS, names::PLAINS, names::PLAINS],
        )
        .graveyard(P0, &[BEARS, SAMBAR])
        .actions(&[
            ME.casts(PAST),
            Resolve,
            stack(1),
            Resolve,
            ME.picks(BEARS),
            stack(0),
            ME.controls(BEARS, 2),
            ME.controls(SAMBAR, 1),
        ]),
    Scenario::new("Twilight Diviner copies a creature cast from a graveyard once each turn")
        .interaction(&[CRAWLER])
        .permanents(P0, &[Permanent::new(DIVINER), Permanent::new(CRAWLER)])
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .graveyard(P0, &[CRAWLER, CRAWLER])
        .actions(&[
            ME.casts(CRAWLER),
            Resolve,
            stack(1),
            Resolve,
            ME.controls(CRAWLER, 3),
            ME.casts(CRAWLER),
            Resolve,
            stack(0),
            ME.controls(CRAWLER, 4),
        ]),
];

/// The scenarios of each card.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (SELLSWORD, DIED),
    (BREACHER, &[ENTERING_WAYS[0]]),
    (FUTURE, &[ENTERING_WAYS[1]]),
    (
        DYADRINE,
        &[ENTERING_WAYS[2], ENTERING_WAYS[3], ENTERING_MEETS[0]],
    ),
    (XU_IFIT, &[ENTERING_WAYS[4], ENTERING_MEETS[1]]),
    (MEDITATION, &[ENTERING_WAYS[5], ENTERING_WAYS[6]]),
    (INQUISITOR, &[ENTERING_WAYS[7]]),
    (CROWN, &[OFFERED_COPIES[0], OFFERED_COPIES[1]]),
    (DIVINER, &[OFFERED_COPIES[2], OFFERED_COPIES[3]]),
];
