//! Counters put on a permanent ([CR 122.6](https://yawgatog.com/resources/magic-rules/#R1226))
//! and adapt ([CR 701.46](https://yawgatog.com/resources/magic-rules/#R70146)), and the counters
//! riot, unleash, graft, amplify and tribute give.

use vellum_engine::TurnStep;
use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, P1, Permanent, Scenario};

use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const SHARK: &str = names::SHARKTOCRAB;
const CREATURE: &str = props::GREEN_CREATURE.card;

/// Sharktocrab adapts, which puts a +1/+1 counter on it ([CR 701.46a]): "If this permanent
/// has no +1/+1 counters on it, put N +1/+1 counters on it." That triggers its "whenever one
/// or more +1/+1 counters are put on this creature", which taps the opponent's creature, and
/// the creature, already tapped, stays tapped through its controller's next untap step (the
/// card's ruling).
///
/// [CR 701.46a]: https://yawgatog.com/resources/magic-rules/#R70146a
pub const COUNTERS_PUT: &[Scenario] = &[Scenario::new(
    "Sharktocrab adapts and its tapped target stays tapped through its next untap step",
)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[
        SHARK,
        names::FOREST,
        names::FOREST,
        names::ISLAND,
        names::ISLAND,
    ],
)
.permanents(P1, &[Permanent::new(CREATURE).tapped()])
.library(P0, &[names::ISLAND, names::ISLAND])
.library(P1, &[names::ISLAND, names::ISLAND])
.actions(&[
    ME.activates(SHARK, 0),
    Resolve,
    ME.counters(SHARK, CounterKind::PlusOne, 1),
    Resolve,
    THEM.tapped(CREATURE, 1),
    ME.passes(),
    ME.done_attacking(),
    advance_to(2, TurnStep::Upkeep),
    THEM.tapped(CREATURE, 1),
])];

const WRECKER: &str = names::GHOR_CLAN_WRECKER;
const REVELER: &str = names::DEAD_REVELER;
const SPIDER: &str = names::AQUASTRAND_SPIDER;

/// Riot ([CR 702.136a]): "“Riot” means “You may have this permanent enter with an additional
/// +1/+1 counter on it. If you don't, it gains haste.”" Ghor-Clan Wrecker declines the counter
/// and attacks the turn it enters.
///
/// [CR 702.136a]: https://yawgatog.com/resources/magic-rules/#R702136a
pub const RIOT: &[Scenario] = &[
    Scenario::new("Ghor-Clan Wrecker enters with haste and attacks")
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &[WRECKER])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .actions(&[
            ME.casts(WRECKER),
            Resolve,
            ME.no(),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WRECKER),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
        ]),
];

/// Unleash ([CR 702.98a]): "“Unleash” means “You may have this permanent enter with an
/// additional +1/+1 counter on it” and “This permanent can't block as long as it has a +1/+1
/// counter on it.”" Dead Reveler takes the counter and can't block the opponent's creature.
///
/// [CR 702.98a]: https://yawgatog.com/resources/magic-rules/#R70298a
pub const UNLEASH: &[Scenario] =
    &[
        Scenario::new("Dead Reveler enters with a counter and can't block")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[REVELER])
            .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
            .battlefield(P1, &[CREATURE])
            .actions(&[
                ME.casts(REVELER),
                Resolve,
                ME.yes(),
                ME.counters(REVELER, CounterKind::PlusOne, 1),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(CREATURE),
                advance_to(2, TurnStep::EndOfCombat),
                ME.life(18),
            ]),
    ];

/// Graft ([CR 702.58a]): "“Graft N” means “This permanent enters with N +1/+1 counters on it”
/// and “Whenever another creature enters, if this permanent has a +1/+1 counter on it, you may
/// move a +1/+1 counter from this permanent onto that creature.”" Aquastrand Spider moves one
/// of its two counters onto Grizzly Bears as the Bears enter.
///
/// [CR 702.58a]: https://yawgatog.com/resources/magic-rules/#R70258a
pub const GRAFT: &[Scenario] =
    &[
        Scenario::new("Aquastrand Spider moves a counter onto an entering Grizzly Bears")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[SPIDER, CREATURE])
            .battlefield(
                P0,
                &[names::FOREST, names::FOREST, names::FOREST, names::FOREST],
            )
            .actions(&[
                ME.casts(SPIDER),
                Resolve,
                ME.casts(CREATURE),
                Resolve,
                Resolve,
                ME.yes(),
                ME.counters(SPIDER, CounterKind::PlusOne, 1),
                ME.counters(CREATURE, CounterKind::PlusOne, 1),
                ME.pt(CREATURE, 3, 3),
            ]),
    ];

const MARE: &str = names::LOCH_MARE;

/// Loch Mare enters with three -1/-1 counters, removes one to draw a card and then two more
/// to tap and stun a creature: costs that remove counters of any kind ([CR 122.1]): "Counters
/// with the same name or description are interchangeable." With one kind on it, its player
/// is never asked which.
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
pub const ANY_COUNTER_COSTS: &[Scenario] =
    &[
        Scenario::new("Loch Mare removes one counter to draw, then two to tap and stun a creature")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[MARE])
            .battlefield(P0, &[names::ISLAND; 7])
            .battlefield(P1, &[CREATURE])
            .library(P0, &[names::ISLAND, names::ISLAND])
            .library(P1, &[names::ISLAND, names::ISLAND])
            .actions(&[
                ME.casts(MARE),
                Resolve,
                ME.counters(MARE, CounterKind::MinusOne, 3),
                ME.pt(MARE, 1, 2),
                ME.activates(MARE, 1),
                Resolve,
                ME.counters(MARE, CounterKind::MinusOne, 2),
                ME.pt(MARE, 2, 3),
                ME.activates(MARE, 2),
                ME.targets(CREATURE),
                Resolve,
                ME.counters(MARE, CounterKind::MinusOne, 0),
                ME.pt(MARE, 4, 5),
                THEM.tapped(CREATURE, 1),
                THEM.counters(CREATURE, CounterKind::Stun, 1),
            ]),
    ];

const ELVEN_RITE: &str = names::ELVEN_RITE;
const FLIER: &str = props::FLIER.card;

/// Distributing counters among targets ([CR 601.2d]): "If the spell requires the player to
/// divide or distribute an effect (such as damage or counters) among one or more targets, the
/// player announces the division. Each of these targets must receive at least one of whatever
/// is being divided." Elven Rite puts one +1/+1 counter on each of two creatures, or two on
/// one creature.
///
/// [CR 601.2d]: https://yawgatog.com/resources/magic-rules/#R6012d
pub const DISTRIBUTED: &[Scenario] = &[
    Scenario::new("Elven Rite puts one +1/+1 counter on each of two creatures")
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &[ELVEN_RITE])
        .battlefield(P0, &[names::FOREST, names::FOREST, CREATURE, FLIER])
        .actions(&[
            ME.casts(ELVEN_RITE),
            ME.target_count(2),
            ME.targets(CREATURE),
            Resolve,
            ME.counters(CREATURE, CounterKind::PlusOne, 1),
            ME.counters(FLIER, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Elven Rite puts two +1/+1 counters on one creature")
        .at(1, P0, TurnStep::PrecombatMain)
        .hand(P0, &[ELVEN_RITE])
        .battlefield(P0, &[names::FOREST, names::FOREST, CREATURE, FLIER])
        .actions(&[
            ME.casts(ELVEN_RITE),
            ME.target_count(1),
            ME.targets(CREATURE),
            Resolve,
            ME.counters(CREATURE, CounterKind::PlusOne, 2),
            ME.counters(FLIER, CounterKind::PlusOne, 0),
        ]),
];
const WARHAWK: &str = names::AVEN_WARHAWK;
const BRUTE: &str = names::THUNDER_BRUTE;

/// Amplify ([CR 702.38a]): "“Amplify N” means “As this object enters, reveal any number of
/// cards from your hand that share a creature type with it. This permanent enters with N +1/+1
/// counters on it for each card revealed this way.”" Aven Warhawk, a Bird Soldier with amplify
/// 1, reveals two Soldier cards and enters as a 4/4.
///
/// [CR 702.38a]: https://yawgatog.com/resources/magic-rules/#R70238a
pub const AMPLIFY: &[Scenario] =
    &[
        Scenario::new("Aven Warhawk reveals two Soldiers and enters as a 4/4")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[WARHAWK, names::ELITE_VANGUARD, names::ELITE_VANGUARD])
            .battlefield(P0, &[names::PLAINS; 5])
            .actions(&[
                ME.casts(WARHAWK),
                Resolve,
                ME.picks_up_to(names::ELITE_VANGUARD),
                ME.picks_up_to(names::ELITE_VANGUARD),
                ME.counters(WARHAWK, CounterKind::PlusOne, 2),
                ME.pt(WARHAWK, 4, 4),
            ]),
    ];

/// Tribute ([CR 702.104a]): "“Tribute N” means “As this creature enters, choose an opponent.
/// That player may put an additional N +1/+1 counters on it as it enters.”" The opponent
/// declines Thunder Brute's tribute, so its "if tribute wasn't paid" ability ([CR 702.104b])
/// gives it haste and it attacks the turn it enters.
///
/// [CR 702.104a]: https://yawgatog.com/resources/magic-rules/#R702104a
/// [CR 702.104b]: https://yawgatog.com/resources/magic-rules/#R702104b
pub const TRIBUTE: &[Scenario] =
    &[
        Scenario::new("Thunder Brute's tribute declined, so it has haste")
            .at(1, P0, TurnStep::PrecombatMain)
            .hand(P0, &[BRUTE])
            .battlefield(P0, &[names::MOUNTAIN; 6])
            .actions(&[
                ME.casts(BRUTE),
                Resolve,
                THEM.no(),
                stack(1),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BRUTE),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(15),
            ]),
    ];
