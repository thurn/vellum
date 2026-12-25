//! Gods that return from the graveyard as temples ([CR 712.11a]), and what they and Bloodletter
//! of Aclazotz replace: how much noncombat damage a source deals, where an instant goes as it
//! resolves ([CR 702.88a]) and how much life a player loses ([CR 120.3a]). Ojer Taq triples
//! creature tokens, and its temple asks how many creatures attacked.
//!
//! [CR 712.11a]: https://yawgatog.com/resources/magic-rules/#R71211a
//! [CR 702.88a]: https://yawgatog.com/resources/magic-rules/#R70288a
//! [CR 120.3a]: https://yawgatog.com/resources/magic-rules/#R1203a

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const ACLAZOTZ: &str = names::ACLAZOTZ_DEEPEST_BETRAYAL;
const AXONIL: &str = names::OJER_AXONIL_DEEPEST_MIGHT;
const KASLEM: &str = names::OJER_KASLEM_DEEPEST_GROWTH;
const PAKPATIQ: &str = names::OJER_PAKPATIQ_DEEPEST_EPOCH;
const BLOODLETTER: &str = names::BLOODLETTER_OF_ACLAZOTZ;
const TAQ: &str = names::OJER_TAQ_DEEPEST_FOUNDATION;
const CIVILIZATION: &str = "Temple of Civilization";
const ALARM: &str = names::RAISE_THE_ALARM;
const ARTISAN: &str = names::METICULOUS_ARTISAN;
const SOLDIER: &str = "Soldier Token";
const TEMPLE_OF_POWER: &str = "Temple of Power";
const TEMPLE_OF_TIME: &str = "Temple of Cyclical Time";
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const FURNACE: &str = names::FURNACE_OF_RATH;
const HELIX: &str = names::LIGHTNING_HELIX;
const IMAGE: &str = names::PHANTASMAL_IMAGE;
const MURDER: &str = names::MURDER;
const PINGER: &str = names::GOBLIN_FIRESLINGER;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;

/// "Return it to the battlefield tapped and transformed under its owner's control." A card that
/// is not double-faced and copies such a God stays in the graveyard ([CR 712.11a]): "If a player
/// is instructed to put a card that isn't a double-faced card onto the battlefield transformed or
/// converted, that card stays in its current zone."
///
/// [CR 712.11a]: https://yawgatog.com/resources/magic-rules/#R71211a
pub const RETURNS_TAPPED: &[Scenario] = &[
    Scenario::new("a God that dies returns as a tapped temple")
        .interaction(&[MURDER])
        .battlefield(P0, &[AXONIL, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.controls(TEMPLE_OF_POWER, 1),
            ME.tapped(TEMPLE_OF_POWER, 1),
            ME.controls(AXONIL, 0),
        ]),
    Scenario::new("a God dies under another player's control and returns under its owner's")
        .interaction(&[names::CONTROL_MAGIC, MURDER])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[AXONIL])
        .hand(P0, &[names::CONTROL_MAGIC, MURDER])
        .actions(&[
            ME.casts(names::CONTROL_MAGIC),
            Resolve,
            ME.controls(AXONIL, 1),
            ME.casts(MURDER),
            Resolve,
            Resolve,
            THEM.controls(TEMPLE_OF_POWER, 1),
            THEM.tapped(TEMPLE_OF_POWER, 1),
            ME.controls(TEMPLE_OF_POWER, 0),
        ]),
    Scenario::new("a Phantasmal Image that copies a God stays in the graveyard")
        .interaction(&[IMAGE, names::DIABOLIC_EDICT])
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP])
        .battlefield(P1, &[AXONIL])
        .hand(P0, &[IMAGE, names::DIABOLIC_EDICT])
        .actions(&[
            ME.casts(IMAGE),
            Resolve,
            ME.picks_up_to(AXONIL),
            ME.controls(AXONIL, 1),
            ME.casts(names::DIABOLIC_EDICT),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, IMAGE, 1),
            ME.controls(TEMPLE_OF_POWER, 0),
        ]),
];

/// "... under its owner's control with three time counters on it." Each mana it adds takes one.
pub const RETURNS_WITH_COUNTERS: &[Scenario] = &[
    Scenario::new("a God returns as a tapped temple with three time counters")
        .interaction(&[MURDER])
        .battlefield(P0, &[PAKPATIQ, SWAMP, SWAMP, SWAMP])
        // The land keeps the turn from passing, which would untap the temple.
        .hand(P0, &[MURDER, ISLAND])
        .actions(&[
            ME.casts(MURDER),
            // Murder is an instant cast from the hand, so it gains rebound first.
            Resolve,
            Resolve,
            Resolve,
            ME.tapped(TEMPLE_OF_TIME, 1),
            ME.counters(TEMPLE_OF_TIME, CounterKind::Time, 3),
        ]),
    Scenario::new("a temple with a time counter left cannot transform")
        .permanents(
            P0,
            &[
                Permanent::new(PAKPATIQ)
                    .transformed()
                    .counters(CounterKind::Time, 1),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .hand(P0, &[ISLAND])
        .actions(&[ME.can_activate(TEMPLE_OF_TIME, false)]),
    Scenario::new("a temple with no time counters transforms into its God")
        .permanents(
            P0,
            &[
                Permanent::new(PAKPATIQ).transformed(),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .actions(&[
            ME.activates(TEMPLE_OF_TIME, 1),
            Resolve,
            ME.controls(PAKPATIQ, 1),
        ]),
];

/// "If a red source you control would deal an amount of noncombat damage less than Ojer Axonil's
/// power to an opponent, that source deals damage equal to Ojer Axonil's power instead." With an
/// effect that doubles the damage, the player dealt it chooses the order ([CR 616.1]).
///
/// [CR 616.1]: https://yawgatog.com/resources/magic-rules/#R6161
pub const DAMAGE_RAISED: &[Scenario] = &[
    Scenario::new("3 noncombat damage of a red source becomes 4")
        .interaction(&[BOLT])
        .battlefield(P0, &[AXONIL, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("the controller's own damage and combat damage are untouched")
        .interaction(&[BOLT, names::HILL_GIANT])
        .battlefield(P0, &[AXONIL, MOUNTAIN, names::HILL_GIANT])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(17),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(names::HILL_GIANT),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(17),
        ]),
    Scenario::new("3 damage doubled before it would be raised is 6")
        .interaction(&[BOLT, FURNACE])
        .battlefield(P0, &[AXONIL, FURNACE, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(FURNACE),
            THEM.life(14),
        ]),
    Scenario::new("3 damage raised to 4 before it is doubled is 8")
        .interaction(&[BOLT, FURNACE])
        .battlefield(P0, &[AXONIL, FURNACE, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(AXONIL),
            THEM.life(12),
        ]),
];

/// "Activate only if red sources you controlled dealt 4 or more noncombat damage this turn." A
/// spell's damage to a creature and an ability's to a player add up.
pub const DAMAGE_COUNTED: &[Scenario] =
    &[
        Scenario::new("1 damage to a player and 3 to a creature let the temple transform")
            .interaction(&[BOLT, PINGER, names::HILL_GIANT])
            .permanents(
                P0,
                &[
                    Permanent::new(AXONIL).transformed(),
                    Permanent::new(PINGER),
                    Permanent::new(MOUNTAIN),
                    Permanent::new(MOUNTAIN),
                    Permanent::new(MOUNTAIN),
                    Permanent::new(MOUNTAIN),
                ],
            )
            .battlefield(P1, &[names::HILL_GIANT])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.activates(PINGER, 0),
                ME.targets_player(THEM),
                Resolve,
                ME.can_activate(TEMPLE_OF_POWER, false),
                ME.casts(BOLT),
                ME.targets(names::HILL_GIANT),
                Resolve,
                ME.activates(TEMPLE_OF_POWER, 1),
                Resolve,
                ME.controls(AXONIL, 1),
            ]),
    ];

const PAKPATIQ_BOLTS: Scenario = Scenario::setup()
    .interaction(&[BOLT])
    .permanents(
        P0,
        &[
            // Tapped, so that nothing asks whether it attacks on the way to the next upkeep.
            Permanent::new(PAKPATIQ).tapped(),
            Permanent::new(MOUNTAIN),
        ],
    )
    .battlefield(P1, &[ISLAND, ISLAND])
    .hand(P0, &[BOLT])
    .hand(P1, &[names::COUNTERSPELL])
    .library(P0, &[ISLAND; 10])
    .library(P1, &[ISLAND; 10]);

/// "Whenever you cast an instant spell from your hand, it gains rebound." It is exiled as it
/// resolves, cast again at the next upkeep, and then goes to the graveyard, since that time it
/// was not cast from a hand. A countered spell never resolves.
pub const INSTANTS_REBOUND: &[Scenario] = &[
    PAKPATIQ_BOLTS
        .titled("an instant given rebound is cast again at the next upkeep")
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(17),
            ME.has(Zone::Exile, BOLT, 1),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
            ME.has(Zone::Graveyard, BOLT, 1),
        ]),
    PAKPATIQ_BOLTS
        .titled("a countered instant given rebound goes to the graveyard")
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.passes(),
            THEM.casts(names::COUNTERSPELL),
            stack(0),
            THEM.life(20),
            ME.has(Zone::Graveyard, BOLT, 1),
            ME.has(Zone::Exile, BOLT, 0),
        ]),
];

/// "If an opponent would lose life during your turn, they lose twice that much life instead." The
/// damage keeps its number, so lifelink's and other gains do too, and life paid is life lost
/// ([CR 119.4]).
///
/// [CR 119.4]: https://yawgatog.com/resources/magic-rules/#R1194
pub const LOSING_TWICE: &[Scenario] = &[
    Scenario::new("3 damage costs an opponent 6 life and gives 3")
        .interaction(&[HELIX])
        .battlefield(P0, &[BLOODLETTER, MOUNTAIN, names::PLAINS])
        .hand(P0, &[HELIX])
        .actions(&[
            ME.casts(HELIX),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
            ME.life(23),
        ]),
    Scenario::new("two of them make 3 damage cost 12 life")
        .interaction(&[BOLT])
        .battlefield(P0, &[BLOODLETTER, BLOODLETTER, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(8),
        ]),
    Scenario::new("an opponent loses no more during their own turn")
        .interaction(&[BOLT])
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[BLOODLETTER])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("a payment of 1 life costs an opponent 2")
        .interaction(&[names::POLLUTED_DELTA])
        .battlefield(P0, &[BLOODLETTER, names::PLAINS])
        .battlefield(P1, &[names::POLLUTED_DELTA])
        .library(P1, &[ISLAND; 3])
        .actions(&[THEM.activates(names::POLLUTED_DELTA, 0), THEM.life(18)]),
];

/// "You may put a creature card and/or a land card from among them onto the battlefield." Both
/// enter, and the rest go to the bottom.
pub const ONE_OF_EACH_KIND: &[Scenario] = &[
    KASLEM_HITS
        .titled("a creature card and a land card enter from among the six revealed")
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KASLEM),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.yes(),
            ME.yes(),
            THEM.life(14),
            ME.controls(BEARS, 1),
            ME.controls(names::FOREST, 1),
            ME.has_cards(Zone::Library, 5),
        ]),
    KASLEM_HITS
        .titled("a land card enters alone where the creature card is declined")
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(KASLEM),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.no(),
            ME.yes(),
            ME.controls(BEARS, 0),
            ME.controls(names::FOREST, 1),
            ME.has_cards(Zone::Library, 6),
        ]),
];

const KASLEM_HITS: Scenario = Scenario::setup()
    .interaction(&[BOLT])
    .battlefield(P0, &[KASLEM])
    .library(P0, &[BOLT, BEARS, BOLT, names::FOREST, BOLT, BOLT, BOLT]);

const ACLAZOTZ_ATTACKS: Scenario = Scenario::setup()
    .interaction(&[BOLT])
    .battlefield(P0, &[ACLAZOTZ])
    .library(P0, &[ISLAND; 3]);

/// "Each opponent discards a card. For each opponent who can't, you draw a card."
pub const DISCARD_OR_DRAW: &[Scenario] = &[
    ACLAZOTZ_ATTACKS
        .titled("an opponent with no card in hand has you draw one")
        .interaction(&[])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ACLAZOTZ),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    ACLAZOTZ_ATTACKS
        .titled("an opponent who discards a land card gives you a Bat and no card")
        .hand(P1, &[SWAMP, BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ACLAZOTZ),
            Resolve,
            THEM.picks(SWAMP),
            THEM.has(Zone::Graveyard, SWAMP, 1),
            Resolve,
            ME.controls("Bat Token", 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
    ACLAZOTZ_ATTACKS
        .titled("an opponent who discards a spell gives you nothing")
        .hand(P1, &[SWAMP, BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ACLAZOTZ),
            Resolve,
            THEM.picks(BOLT),
            THEM.has(Zone::Graveyard, BOLT, 1),
            ME.controls("Bat Token", 0),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// "If one or more creature tokens would be created under your control, three times that many of
/// those tokens are created instead."
const CREATURE_TOKENS_TRIPLED: &[Scenario] = &[
    Scenario::new("creature tokens are created in threes")
        .interaction(&[ALARM])
        .battlefield(P0, &[TAQ, PLAINS, PLAINS])
        .hand(P0, &[ALARM])
        .actions(&[ME.casts(ALARM), Resolve, ME.controls(SOLDIER, 6)]),
    Scenario::new("an opponent's creature tokens keep their number")
        .interaction(&[ALARM])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[TAQ])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[ALARM])
        .actions(&[THEM.casts(ALARM), Resolve, THEM.controls(SOLDIER, 2)]),
    // CR 614.5: each of them gets one opportunity to affect the event.
    Scenario::new("creature tokens doubled and tripled are six times as many")
        .interaction(&[ALARM, names::DOUBLING_SEASON])
        .battlefield(P0, &[TAQ, names::DOUBLING_SEASON, PLAINS, PLAINS])
        .hand(P0, &[ALARM])
        .actions(&[ME.casts(ALARM), Resolve, ME.controls(SOLDIER, 12)]),
    // The Frog that Quina adds is a creature token of the same event as the Treasure.
    Scenario::new("a Treasure stays one and the Frog added beside it becomes three")
        .interaction(&[ARTISAN, names::QUINA_QU_GOURMET])
        .battlefield(P0, &[TAQ, names::QUINA_QU_GOURMET])
        .permanents(P0, &[Permanent::new(MOUNTAIN); 4])
        .hand(P0, &[ARTISAN])
        .actions(&[
            ME.casts(ARTISAN),
            Resolve,
            Resolve,
            ME.controls("Treasure Token", 1),
            ME.controls("Frog Token", 3),
        ]),
    Scenario::new("a token that copies a creature is created three times")
        .interaction(&[names::RITE_OF_REPLICATION])
        .battlefield(P0, &[TAQ, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[names::RITE_OF_REPLICATION])
        .actions(&[
            ME.casts(names::RITE_OF_REPLICATION),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 3),
        ]),
];

/// "Activate only if you attacked with three or more creatures this turn and only as a sorcery."
const THREE_ATTACKED: &[Scenario] = &[
    Scenario::new("a temple transforms once three creatures have attacked")
        .permanents(P0, &[Permanent::new(TAQ).transformed()])
        .battlefield(P0, &[BEARS, BEARS, BEARS, PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.can_activate(CIVILIZATION, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            ME.activates(CIVILIZATION, 1),
            Resolve,
            ME.controls(TAQ, 1),
            ME.tapped(TAQ, 1),
        ]),
    Scenario::new("two creatures that attacked are too few for a temple")
        .permanents(P0, &[Permanent::new(TAQ).transformed()])
        .battlefield(P0, &[BEARS, BEARS, BEARS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[PLAINS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(BEARS),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.can_activate(CIVILIZATION, false),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TAQ, CREATURE_TOKENS_TRIPLED),
    (TAQ, THREE_ATTACKED),
    (AXONIL, RETURNS_TAPPED),
    (AXONIL, DAMAGE_RAISED),
    (AXONIL, DAMAGE_COUNTED),
    (PAKPATIQ, RETURNS_WITH_COUNTERS),
    (PAKPATIQ, INSTANTS_REBOUND),
    (BLOODLETTER, LOSING_TWICE),
    (KASLEM, ONE_OF_EACH_KIND),
    (ACLAZOTZ, DISCARD_OR_DRAW),
];
