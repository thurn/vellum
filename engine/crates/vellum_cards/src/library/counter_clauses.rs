//! Counters of every kind together, doubled, taken from among permanents and put in place of
//! damage ([CR 122.1](https://yawgatog.com/resources/magic-rules/#R1221)), and an object that
//! becomes colorless.

use vellum_engine::card::{Colors, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const GIANT: &str = names::CRYSTALLINE_GIANT;
const PLUS: CounterKind = CounterKind::PlusOne;
const CHARGE: CounterKind = CounterKind::Charge;
const BEAR: &str = props::GREEN_CREATURE.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const NOIR: &str = names::SPIDER_MAN_NOIR;
const MILES: &str = names::MILES_MORALES;
const ULTIMATE: &str = "Ultimate Spider-Man";
const IRON_SPIDER: &str = names::IRON_SPIDER_STARK_UPGRADE;
const ANTI_VENOM: &str = names::ANTI_VENOM_HORRIFYING_HEALER;
const ISLAND: Permanent = Permanent::new(names::ISLAND);

/// "Surveil X, where X is the number of counters on it" counts a charge counter beside the
/// +1/+1 counter Spider-Man Noir puts on the lone attacker, and none of his own.
pub const EVERY_KIND_COUNTED: &[Scenario] =
    &[
        Scenario::new("The surveil counts every kind of counter on the lone attacker")
            .permanents(
                P0,
                &[
                    Permanent::new(NOIR).counters(PLUS, 3),
                    Permanent::new(BEAR).counters(CHARGE, 1),
                ],
            )
            .library(P0, &[names::ISLAND, names::SWAMP, names::PLAINS])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEAR),
                ME.done_attacking(),
                Resolve,
                ME.picks_up_to(names::ISLAND),
                ME.picks_up_to(names::SWAMP),
                ME.counters(BEAR, PLUS, 1),
                ME.has(Zone::Graveyard, names::ISLAND, 1),
                ME.has(Zone::Graveyard, names::SWAMP, 1),
                ME.has(Zone::Graveyard, names::PLAINS, 0),
            ]),
    ];

/// "Double the number of each kind of counter" ([CR 701.10e]): "To double the number of a kind
/// of counters on a player or permanent, give that player or permanent as many of those
/// counters as that player or permanent already has." Ultimate Spider-Man doubles his own two
/// kinds, and leaves a creature that is neither a Spider nor legendary as it was. "Becomes
/// colorless" takes away all his colors.
///
/// [CR 701.10e]: https://yawgatog.com/resources/magic-rules/#R70110e
pub const EVERY_KIND_DOUBLED: &[Scenario] = &[
    Scenario::new("Each kind of counter is doubled on Spiders and legendary creatures")
        .permanents(
            P0,
            &[
                Permanent::new(MILES).transformed().counters(CHARGE, 3),
                Permanent::new(BEAR).counters(PLUS, 1),
                ISLAND,
                ISLAND,
            ],
        )
        .actions(&[
            // Camouflage puts the second kind of counter on him.
            ME.activates(ULTIMATE, 0),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEAR),
            ME.done_attacking(),
            Resolve,
            ME.counters(ULTIMATE, PLUS, 2),
            ME.counters(ULTIMATE, CHARGE, 6),
            ME.counters(BEAR, PLUS, 1),
        ]),
    Scenario::new("Camouflage makes Ultimate Spider-Man colorless")
        .permanents(P0, &[Permanent::new(MILES).transformed(), ISLAND, ISLAND])
        .actions(&[
            ME.activates(ULTIMATE, 0),
            Resolve,
            ME.pt(ULTIMATE, 5, 4),
            ME.colored(Zone::Battlefield, ULTIMATE, Colors::NONE),
        ]),
];

/// "Remove two +1/+1 counters from among artifacts you control" ([CR 118.3]): "A player can't
/// pay a cost without having the necessary resources to pay it fully." Both counters may come
/// from one artifact, or one from each of two, and a creature that is no artifact gives none.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
pub const REMOVED_FROM_AMONG: &[Scenario] = &[
    Scenario::new("One artifact gives both counters, picked twice")
        .permanents(
            P0,
            &[
                Permanent::new(IRON_SPIDER).counters(PLUS, 2),
                Permanent::new(THOPTER).counters(PLUS, 2),
                Permanent::new(BEAR).counters(PLUS, 2),
                ISLAND,
                ISLAND,
            ],
        )
        .library(P0, &[names::ISLAND; 2])
        .actions(&[
            ME.activates(IRON_SPIDER, 1),
            ME.picks(THOPTER),
            ME.picks(THOPTER),
            ME.counters(THOPTER, PLUS, 0),
            ME.counters(IRON_SPIDER, PLUS, 2),
            ME.counters(BEAR, PLUS, 2),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
    Scenario::new("Two artifacts give one counter each")
        .permanents(
            P0,
            &[
                Permanent::new(IRON_SPIDER).counters(PLUS, 2),
                Permanent::new(THOPTER).counters(PLUS, 2),
                ISLAND,
                ISLAND,
            ],
        )
        .library(P0, &[names::ISLAND; 2])
        .actions(&[
            ME.activates(IRON_SPIDER, 1),
            ME.picks(IRON_SPIDER),
            ME.picks(THOPTER),
            ME.counters(IRON_SPIDER, PLUS, 1),
            ME.counters(THOPTER, PLUS, 1),
            Resolve,
            ME.has(Zone::Hand, names::ISLAND, 1),
        ]),
];

/// "If damage would be dealt to Anti-Venom, prevent that damage and put that many +1/+1
/// counters on him" ([CR 615.5]): "Some prevention effects also include an additional effect,
/// which may refer to the amount of damage that was prevented." Two blockers' damage gives
/// one total, and damage that can't be prevented is dealt and still counted ([CR 615.12]).
///
/// [CR 615.5]: https://yawgatog.com/resources/magic-rules/#R6155
/// [CR 615.12]: https://yawgatog.com/resources/magic-rules/#R61512
pub const PUT_FOR_DAMAGE: &[Scenario] = &[
    Scenario::new("The damage of two blockers becomes counters on Anti-Venom")
        .permanents(P0, &[Permanent::new(ANTI_VENOM)])
        .battlefield(P1, &[BEAR, props::VANILLA.card])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ANTI_VENOM),
            Action::choose(P1, DecisionKind::Blocker, BEAR),
            Action::choose(P1, DecisionKind::Blocker, props::VANILLA.card),
            ME.chooses(DecisionKind::DamageDivision, props::VANILLA.card),
            ME.chooses(DecisionKind::DamageDivision, BEAR),
            advance_to(1, TurnStep::EndOfCombat),
            ME.counters(ANTI_VENOM, PLUS, 4),
            ME.pt(ANTI_VENOM, 9, 9),
        ]),
    Scenario::new("Stomp's damage that can't be prevented is dealt and still counted")
        .interaction(&[names::BONECRUSHER_GIANT])
        .hand(P0, &[names::BONECRUSHER_GIANT])
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
        .permanents(P1, &[Permanent::new(ANTI_VENOM)])
        .actions(&[
            ME.casts_face(names::BONECRUSHER_GIANT, FaceIx::BACK),
            ME.targets(ANTI_VENOM),
            Resolve,
            THEM.counters(ANTI_VENOM, PLUS, 2),
            THEM.pt(ANTI_VENOM, 7, 7),
        ]),
];

/// After ten combats the Giant has exactly one of each counter, regardless of the order it
/// picked them. Its next trigger still goes on the stack and resolving it adds no counter.
const MISSING_COUNTERS: &[Scenario] =
    &[
        Scenario::new("Crystalline Giant gets each kind once and stops when it has them all")
            .at(1, P0, TurnStep::PrecombatMain)
            .interaction(&[names::MEEKSTONE, names::RELIQUARY_TOWER])
            .permanents(
                P0,
                &[
                    Permanent::new(GIANT).tapped(),
                    Permanent::new(names::MEEKSTONE),
                    Permanent::new(names::RELIQUARY_TOWER),
                ],
            )
            .battlefield(P1, &[names::RELIQUARY_TOWER])
            .library(P0, &[names::ISLAND; 11])
            .library(P1, &[names::ISLAND; 11])
            .actions(&[
                advance_to(20, TurnStep::BeginningOfCombat),
                stack(0),
                advance_to(21, TurnStep::BeginningOfCombat),
                stack(1),
                Resolve,
                ME.counters(GIANT, CounterKind::Flying, 1),
                ME.counters(GIANT, CounterKind::FirstStrike, 1),
                ME.counters(GIANT, CounterKind::Deathtouch, 1),
                ME.counters(GIANT, CounterKind::Hexproof, 1),
                ME.counters(GIANT, CounterKind::Lifelink, 1),
                ME.counters(GIANT, CounterKind::Menace, 1),
                ME.counters(GIANT, CounterKind::Reach, 1),
                ME.counters(GIANT, CounterKind::Trample, 1),
                ME.counters(GIANT, CounterKind::Vigilance, 1),
                ME.counters(GIANT, CounterKind::PlusOne, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GIANT, MISSING_COUNTERS),
    (NOIR, EVERY_KIND_COUNTED),
    (MILES, EVERY_KIND_DOUBLED),
    (IRON_SPIDER, REMOVED_FROM_AMONG),
    (ANTI_VENOM, PUT_FOR_DAMAGE),
];
