//! Mana that a spell counts by what made it, as "for each mana from a Cave spent to cast it"
//! does ([CR 106.3]): "the source of that mana is the source of that ability".
//!
//! [CR 106.3]: https://yawgatog.com/resources/magic-rules/#R1063

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Permanent, Resolve, THEM, stack};

use crate::{names, props};

const COLONY: &str = names::BAT_COLONY;
const CAVE: &str = names::PROMISING_VEIN;
const REMOVAL: &str = names::DISENCHANT;
const BEAR: &str = props::VANILLA.card;
const BAT: &str = "Bat Token";

/// The number is of the mana spent, not of the Caves in play: mana from other lands counts for
/// nothing.
const FROM_A_CAVE: &[Scenario] = &[
    Scenario::new("Two of the three mana from Caves make two Bats")
        .interaction(&[CAVE])
        .battlefield(P0, &[CAVE, CAVE, names::PLAINS])
        .hand(P0, &[COLONY])
        .actions(&[
            ME.casts(COLONY),
            Resolve,
            Resolve,
            ME.controls(BAT, 2),
            ME.tapped(CAVE, 2),
        ]),
    Scenario::new("Mana from Plains alone makes no Bat")
        .interaction(&[CAVE])
        .battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .battlefield(P1, &[CAVE])
        .hand(P0, &[COLONY])
        .actions(&[ME.casts(COLONY), Resolve, Resolve, ME.controls(BAT, 0)]),
    // See CR 608.2h: what was spent to cast it is last known information of the enchantment.
    Scenario::new("The Bats arrive although Bat Colony was destroyed in response")
        .interaction(&[CAVE, REMOVAL])
        .battlefield(P0, &[CAVE, CAVE, names::PLAINS])
        .battlefield(P1, &[names::PLAINS, names::PLAINS])
        .hand(P0, &[COLONY])
        .hand(P1, &[REMOVAL])
        .actions(&[
            ME.casts(COLONY),
            Resolve,
            ME.passes(),
            THEM.casts(REMOVAL),
            Resolve,
            ME.has(Zone::Graveyard, COLONY, 1),
            ME.controls(BAT, 2),
        ]),
    Scenario::new("A Cave you play puts a counter on your creature")
        .interaction(&[CAVE])
        .battlefield(P0, &[COLONY, BEAR])
        .battlefield(P1, &[props::ARTIFACT.card])
        .hand(P0, &[CAVE])
        .actions(&[
            ME.plays(CAVE),
            Resolve,
            ME.counters(BEAR, CounterKind::PlusOne, 1),
        ]),
];

const KALAIN: &str = names::KALAIN_RECLUSIVE_PAINTER;
const ORRERY: &str = names::VEDALKEN_ORRERY;
/// A 3/3 for {G}{W}, which only the Treasures can pay for here.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const TREASURE: Permanent = Permanent::token("Treasure Token");

/// Whether a creature enters with more counters is asked as it enters, so the mana spent to cast
/// it counts although nothing asked about it then (see CR 614.12).
const FROM_A_TREASURE: &[Scenario] =
    &[
        Scenario::new("Treasures spent before Kalain arrives count as the creature enters")
            .interaction(&[ORRERY])
            .battlefield(P0, &[ORRERY, names::SWAMP, names::MOUNTAIN])
            .permanents(P0, &[TREASURE, TREASURE])
            .hand(P0, &[KALAIN, WOLF])
            .actions(&[
                ME.casts(WOLF),
                ME.casts(KALAIN),
                Resolve,
                Resolve,
                Resolve,
                ME.pt(WOLF, 5, 5),
            ]),
    ];

const COIN: &str = names::COIN_OF_MASTERY;
const MYR: &str = names::ALLOY_MYR;
const DOUBLE_MAJOR: &str = names::DOUBLE_MAJOR;

/// "Each creature you control enters with an additional +1/+1 counter on it for each mana from an
/// artifact source spent to cast it."
const FROM_AN_ARTIFACT: &[Scenario] = &[
    Scenario::new("Mana from an artifact creature and from a Treasure each give a counter")
        .interaction(&[MYR])
        .battlefield(P0, &[COIN, MYR])
        .permanents(P0, &[TREASURE])
        .hand(P0, &[WOLF])
        .actions(&[ME.casts(WOLF), Resolve, ME.pt(WOLF, 5, 5)]),
    // See CR 707.10: a copy of a spell isn't cast, so no mana was spent to cast it.
    Scenario::new("The copy of a creature spell cast with Treasures gets no counter")
        .interaction(&[DOUBLE_MAJOR])
        .battlefield(P0, &[COIN, names::FOREST, names::ISLAND])
        .permanents(P0, &[TREASURE, TREASURE])
        .hand(P0, &[WOLF, DOUBLE_MAJOR])
        .actions(&[
            ME.casts(WOLF),
            // Both Treasures, where the other plan spends the Forest's mana and one Treasure's.
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 1 }),
            ME.casts(DOUBLE_MAJOR),
            Resolve,
            Resolve,
            ME.token_pt(WOLF, 3, 3),
            Resolve,
            ME.pt(WOLF, 5, 5),
        ]),
];

const SMAUG: &str = names::SMAUG_WICKED_WORM;
const COUNTERSPELL: &str = names::COUNTERSPELL;

/// "Whenever you cast a spell, if mana from a Treasure was spent to cast it, you draw a card and
/// lose 1 life."
const FROM_A_TREASURE_TO_CAST: &[Scenario] = &[
    Scenario::new("Smaug draws a card for a spell cast with a Treasure and none for one without")
        .interaction(&[names::LIGHTNING_BOLT, names::SHOCK])
        .battlefield(P0, &[SMAUG])
        .permanents(P0, &[TREASURE])
        .hand(P0, &[names::LIGHTNING_BOLT, names::SHOCK, names::MOUNTAIN])
        .library(P0, &[names::PLAINS, names::PLAINS])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.life(19),
            ME.has(Zone::Hand, names::PLAINS, 1),
            Resolve,
            ME.plays(names::MOUNTAIN),
            ME.casts(names::SHOCK),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            ME.life(19),
            THEM.life(15),
        ]),
    // See CR 608.2h: what was spent is known although the spell has left the stack.
    Scenario::new("Smaug draws although the spell was countered in response")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[SMAUG])
        .permanents(P0, &[TREASURE])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .library(P0, &[names::PLAINS, names::PLAINS])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.life(19),
            THEM.life(20),
            ME.has(Zone::Hand, names::PLAINS, 1),
        ]),
    Scenario::new("Smaug ignores a spell an opponent casts with a Treasure")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[SMAUG])
        .permanents(P1, &[TREASURE])
        .hand(P1, &[names::LIGHTNING_BOLT])
        .actions(&[
            THEM.casts(names::LIGHTNING_BOLT),
            THEM.targets_player(ME),
            ME.life(17),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (COLONY, FROM_A_CAVE),
    (KALAIN, FROM_A_TREASURE),
    (COIN, FROM_AN_ARTIFACT),
    (SMAUG, FROM_A_TREASURE_TO_CAST),
];
