//! "With toxic" and "total toxic value", and static abilities that ask whether an opponent has
//! three or more poison counters
//! ([CR 702.164b](https://yawgatog.com/resources/magic-rules/#R702164b)).

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Counters, GameFormat, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const HATCHERY: &str = names::GOLIATH_HATCHERY;
const NURSE: &str = names::PLAGUE_NURSE;
const DEVOTION: &str = names::COMPLEAT_DEVOTION;
/// A creature with toxic 1.
const TOXIC: &str = names::BLOATED_CONTAMINATOR;
/// A 3/1 creature with toxic 2 and nothing else.
const STALKER: &str = names::BRANCHBLIGHT_STALKER;
/// A 1/1 flying creature with toxic 1.
const SYPHONER: &str = names::PESTILENT_SYPHONER;
const BEARS: &str = props::GREEN_CREATURE.card;

/// Three poison counters, which make a player corrupted.
const CORRUPTED: &[Counters] = &[Counters {
    kind: CounterKind::Poison,
    count: 3,
}];

const TOTALS: &[Scenario] = &[
    // "The \"total toxic value\" of a creature is usually just the number after the word toxic on
    // that creature. However, if a creature has gained multiple instances of toxic, the total
    // toxic value of that creature is the sum of those numbers." And "The creature isn't chosen
    // until the corrupted ability resolves."
    Scenario::new("Goliath Hatchery counts toxic that a creature gained in response")
        .interaction(&[NURSE, TOXIC])
        .at(2, P1, TurnStep::End)
        .battlefield(
            P0,
            &[
                HATCHERY,
                NURSE,
                TOXIC,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .library(P0, &[names::ISLAND; 5])
        .player_counters(P1, CORRUPTED)
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            ME.activates(NURSE, 1),
            stack(2),
            Resolve,
            Resolve,
            ME.picks(TOXIC),
            // Two cards, and the card of the draw step that follows.
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("Goliath Hatchery draws nothing for a creature without toxic")
        .interaction(&[NURSE])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[HATCHERY, NURSE, BEARS])
        .library(P0, &[names::ISLAND; 5])
        .player_counters(P1, CORRUPTED)
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.picks(BEARS),
            // The card of the draw step that follows.
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// "Each other creature you control with toxic gains toxic 1": a creature without toxic gains
/// none, and the Nurse itself none.
const GAINS: &[Scenario] = &[Scenario::new(
    "Plague Nurse gives toxic only to its controller's other creatures with toxic",
)
.interaction(&[TOXIC])
.battlefield(
    P0,
    &[
        NURSE,
        TOXIC,
        BEARS,
        names::FOREST,
        names::FOREST,
        names::FOREST,
    ],
)
.actions(&[
    ME.activates(NURSE, 1),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(NURSE),
    ME.attacks_with(BEARS),
    ME.done_attacking(),
    advance_to(1, TurnStep::EndOfCombat),
    THEM.player_counters(CounterKind::Poison, 2),
])];

/// "If that creature has toxic" is read as the spell resolves, of the abilities the creature has
/// then.
const DRAWS: &[Scenario] = &[
    Scenario::new("Compleat Devotion draws a card for a creature with toxic")
        .interaction(&[TOXIC])
        .battlefield(P0, &[TOXIC, names::PLAINS, names::PLAINS])
        .hand(P0, &[DEVOTION])
        .actions(&[
            ME.casts(DEVOTION),
            Resolve,
            ME.pt(TOXIC, 6, 6),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Compleat Devotion draws nothing for a creature that lost its toxic")
        .interaction(&[TOXIC, names::KASMINAS_TRANSMUTATION])
        .battlefield(
            P0,
            &[
                TOXIC,
                names::PLAINS,
                names::PLAINS,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[DEVOTION, names::KASMINAS_TRANSMUTATION])
        .actions(&[
            ME.casts(names::KASMINAS_TRANSMUTATION),
            Resolve,
            ME.casts(DEVOTION),
            Resolve,
            ME.pt(TOXIC, 3, 3),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

const KINZU: &str = names::KINZU_OF_THE_BLEAK_COVEN;

/// The token that Kinzu makes, "except it's 1/1 and has toxic 1", is a creature with toxic.
const COPIES: &[Scenario] = &[Scenario::new(
    "Kinzu of the Bleak Coven's token of a creature without toxic is a creature with toxic",
)
.interaction(&[DEVOTION, BOLT])
.battlefield(
    P0,
    &[KINZU, BEARS, names::MOUNTAIN, names::PLAINS, names::PLAINS],
)
.hand(P0, &[BOLT, DEVOTION])
.library(P0, &[names::ISLAND; 2])
.actions(&[
    ME.casts(BOLT),
    ME.targets(BEARS),
    Resolve,
    Resolve,
    ME.yes(),
    ME.token_pt(BEARS, 1, 1),
    ME.casts(DEVOTION),
    ME.targets(BEARS),
    Resolve,
    ME.token_pt(BEARS, 3, 3),
    ME.has_cards(Zone::Hand, 1),
])];

const HIVE: &str = names::SKRELVS_HIVE;
const COMMUNION: &str = names::NECROGEN_COMMUNION;
const TRANSMUTATION: &str = names::KASMINAS_TRANSMUTATION;
const APOSTLE: &str = names::APOSTLE_OF_INVASION;
const BOLT: &str = names::LIGHTNING_BOLT;

/// Two poison counters, one short of making a player corrupted.
const NOT_YET_CORRUPTED: &[Counters] = &[Counters {
    kind: CounterKind::Poison,
    count: 2,
}];

/// "Creatures you control with toxic have lifelink": which creatures have toxic is read once
/// every effect that gives an ability or takes one away has applied, whichever began first
/// ([CR 613.8b]): "An effect dependent on one or more other effects waits to apply until just
/// after all of those effects have been applied."
///
/// [CR 613.8b]: https://yawgatog.com/resources/magic-rules/#R6138b
const HIVES: &[Scenario] = &[
    Scenario::new("Skrelv's Hive gives lifelink to a creature that gained toxic after it entered")
        .interaction(&[COMMUNION])
        .battlefield(P0, &[HIVE, BEARS, names::SWAMP, names::SWAMP])
        .hand(P0, &[COMMUNION])
        .player_counters(P1, CORRUPTED)
        .actions(&[
            ME.casts(COMMUNION),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(18),
            ME.life(22),
        ]),
    Scenario::new("Skrelv's Hive gives none to a creature that lost toxic after it entered")
        .interaction(&[TOXIC, TRANSMUTATION])
        .battlefield(P0, &[HIVE, TOXIC, names::ISLAND, names::ISLAND])
        .hand(P0, &[TRANSMUTATION])
        .player_counters(P1, CORRUPTED)
        .actions(&[
            ME.casts(TRANSMUTATION),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOXIC),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(19),
            ME.life(20),
        ]),
    Scenario::new("Skrelv's Hive gives none to a creature that lost toxic before it entered")
        .interaction(&[TOXIC, TRANSMUTATION])
        .battlefield(
            P0,
            &[
                TOXIC,
                names::ISLAND,
                names::ISLAND,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[TRANSMUTATION, HIVE])
        .player_counters(P1, CORRUPTED)
        .actions(&[
            ME.casts(TRANSMUTATION),
            Resolve,
            ME.casts(HIVE),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(TOXIC),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(19),
            ME.life(20),
        ]),
    // The damage of all the creatures is dealt at once, so the third counter that one gives is too
    // late for the lifelink of the other.
    Scenario::new("two creatures with toxic that corrupt a player together had no lifelink yet")
        .interaction(&[STALKER, SYPHONER])
        .battlefield(P0, &[HIVE, STALKER, SYPHONER])
        .player_counters(P1, NOT_YET_CORRUPTED)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(STALKER),
            ME.attacks_with(SYPHONER),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.player_counters(CounterKind::Poison, 5),
            THEM.life(16),
            ME.life(20),
        ]),
    POD.titled("Skrelv's Hive needs three poison counters on one opponent, not two on each")
        .interaction(&[
            SYPHONER,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .battlefield(P0, &[HIVE, SYPHONER])
        .player_counters(P1, NOT_YET_CORRUPTED)
        .player_counters(P2, NOT_YET_CORRUPTED)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(SYPHONER),
            attacked(P2),
            advance_to(1, TurnStep::EndOfCombat),
            Player(P2).player_counters(CounterKind::Poison, 3),
            Player(P0).life(40),
        ]),
    POD.titled("Skrelv's Hive needs only one of two opponents to have three poison counters")
        .interaction(&[
            SYPHONER,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .battlefield(P0, &[HIVE, SYPHONER])
        .player_counters(P1, CORRUPTED)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(SYPHONER),
            attacked(P2),
            advance_to(1, TurnStep::EndOfCombat),
            Player(P0).life(41),
        ]),
];

/// A three-seat Commander game with each commander in its owner's command zone.
const POD: Scenario = Scenario::new("pod")
    .seats(3)
    .format(GameFormat::Commander)
    .at(1, P0, TurnStep::PrecombatMain)
    .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
    .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
    .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA]);

/// P0's creature attacks `player`.
const fn attacked(player: vellum_engine::Seat) -> Action {
    Player(P0).answers(DecisionKind::AttackTarget, Pick::Player { player })
}

/// Poison counters that a player gets during combat, and the departure of the only opponent who
/// had three, change what a permanent has at once. "In a multiplayer game, Apostle of Invasion can
/// lose double strike after dealing damage in the first combat damage step if all the opponents
/// that had three or more poison counters left the game."
const APOSTLES: &[Scenario] = &[
    Scenario::new("Apostle of Invasion gains double strike as an opponent gets a third counter")
        .interaction(&[SYPHONER])
        .battlefield(P0, &[APOSTLE, SYPHONER])
        .player_counters(P1, NOT_YET_CORRUPTED)
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SYPHONER),
            ME.done_attacking(),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.player_counters(CounterKind::Poison, 3),
            THEM.life(19),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(APOSTLE),
            ME.done_attacking(),
            advance_to(3, TurnStep::EndOfCombat),
            THEM.life(11),
        ])
        .library(P0, &[names::PLAINS; 3])
        .library(P1, &[names::PLAINS; 3]),
    POD.titled("Apostle of Invasion loses double strike as the only corrupted opponent leaves")
        .interaction(&[
            BOLT,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .battlefield(P0, &[APOSTLE, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .life(P1, 3)
        .player_counters(P1, CORRUPTED)
        .actions(&[
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P1)),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Player(P0).passes(),
            Player(P0).attacks_with(APOSTLE),
            advance_to(1, TurnStep::EndOfCombat),
            Player(P2).life(36),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (HATCHERY, TOTALS),
    (NURSE, GAINS),
    (DEVOTION, DRAWS),
    (KINZU, COPIES),
    (HIVE, HIVES),
    (APOSTLE, APOSTLES),
];
