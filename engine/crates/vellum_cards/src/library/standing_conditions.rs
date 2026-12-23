//! What static abilities ask of the game as they apply ([CR 611.3a]): which step it is, whether a
//! permanent has dealt damage, and which kinds of counters permanents have. Also a card that is
//! cast from a graveyard and enters with a counter, and an attacker that weaker creatures can't
//! block.
//!
//! [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a

use vellum_card::{Castings, CounterKind, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const ZURGO: &str = names::ZURGO_THUNDERS_DECREE;
/// The 1/1 token that mobilize creates.
const WARRIOR: &str = "Warrior Token";
const BOMBARDMENT: &str = names::GOBLIN_BOMBARDMENT;
const GUARDIAN: &str = names::KARAKYK_GUARDIAN;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const VETERAN: &str = names::HUNDRED_BATTLE_VETERAN;
/// "Whenever this creature is dealt damage, it deals that much damage to any target."
const RECKONER: &str = names::BOROS_RECKONER;
const TERMINATE: &str = names::TERMINATE;
const BREAKER: &str = names::FORMATION_BREAKER;
const BEARS: &str = names::GRIZZLY_BEARS;
const ELVES: &str = names::LLANOWAR_ELVES;
const GIANT: &str = names::HILL_GIANT;

/// "During your end step, Warrior tokens you control have 'This token can't be sacrificed.'"
pub const CANT_BE_SACRIFICED: &[Scenario] = &[
    Scenario::new("mobilize can't sacrifice its Warriors during their controller's end step")
        .battlefield(P0, &[ZURGO])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ZURGO),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(WARRIOR, 2),
            advance_to(2, TurnStep::End),
            ME.controls(WARRIOR, 2),
        ]),
    Scenario::new("a cost during the end step can't take a Warrior token")
        .interaction(&[BOMBARDMENT])
        .battlefield(P0, &[ZURGO, BOMBARDMENT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ZURGO),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.activates(BOMBARDMENT, 0),
            ME.targets_player(THEM),
            Resolve,
            ME.controls(WARRIOR, 2),
            ME.controls(ZURGO, 0),
        ]),
    Scenario::new("a cost before the end step can take a Warrior token")
        .interaction(&[BOMBARDMENT])
        .battlefield(P0, &[ZURGO, BOMBARDMENT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ZURGO),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            ME.activates(BOMBARDMENT, 0),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::ChooseObject, WARRIOR),
            Resolve,
            ME.controls(WARRIOR, 1),
            ME.controls(ZURGO, 1),
        ]),
    Scenario::new("a cost during an opponent's end step can take a Warrior token")
        .interaction(&[BOMBARDMENT])
        .battlefield(P0, &[ZURGO, BOMBARDMENT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ZURGO),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            advance_to(2, TurnStep::End),
            THEM.passes(),
            ME.activates(BOMBARDMENT, 0),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::ChooseObject, WARRIOR),
            Resolve,
            ME.controls(WARRIOR, 1),
            ME.controls(ZURGO, 1),
        ]),
];

/// "Hexproof as long as it hasn't dealt damage yet."
pub const HEXPROOF_UNTIL_IT_DEALS_DAMAGE: &[Scenario] = &[
    Scenario::new("a permanent that has dealt no damage can't be an opponent's target")
        .interaction(&[SWORDS])
        .battlefield(P0, &[GUARDIAN])
        .battlefield(P1, &[BEARS, names::PLAINS])
        .hand(P1, &[SWORDS])
        .actions(&[
            // Its only legal target is its caster's own creature.
            THEM.casts(SWORDS),
            THEM.controls(BEARS, 0),
            ME.controls(GUARDIAN, 1),
        ]),
    Scenario::new("a permanent loses its hexproof as it deals combat damage")
        .interaction(&[SWORDS])
        .battlefield(P0, &[GUARDIAN])
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[SWORDS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GUARDIAN),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(14),
            ME.passes(),
            THEM.casts(SWORDS),
            ME.has(Zone::Exile, GUARDIAN, 1),
        ]),
    Scenario::new("a permanent loses its hexproof as it deals damage in a fight")
        .interaction(&[names::PREY_UPON, SWORDS])
        .battlefield(P0, &[GUARDIAN, names::FOREST])
        .battlefield(P1, &[BEARS, names::PLAINS])
        .hand(P0, &[names::PREY_UPON])
        .hand(P1, &[SWORDS])
        .actions(&[
            ME.casts(names::PREY_UPON),
            Resolve,
            THEM.controls(BEARS, 0),
            ME.passes(),
            THEM.casts(SWORDS),
            ME.has(Zone::Exile, GUARDIAN, 1),
        ]),
    Scenario::new("a trigger on the first damage a permanent deals can target it")
        .interaction(&[RECKONER, names::PREY_UPON])
        .battlefield(P0, &[GUARDIAN, names::FOREST])
        .battlefield(P1, &[RECKONER])
        .hand(P0, &[names::PREY_UPON])
        .actions(&[
            ME.casts(names::PREY_UPON),
            Resolve,
            THEM.targets(GUARDIAN),
            Resolve,
            ME.controls(GUARDIAN, 0),
        ]),
    Scenario::new("a permanent that dealt damage and came back is a new one with hexproof")
        .interaction(&[names::EPHEMERATE, names::PREY_UPON, SWORDS, ELVES])
        .battlefield(P0, &[GUARDIAN, names::FOREST, names::PLAINS])
        .battlefield(P1, &[BEARS, ELVES, names::PLAINS])
        .hand(P0, &[names::PREY_UPON, names::EPHEMERATE])
        .hand(P1, &[SWORDS])
        .actions(&[
            ME.casts(names::PREY_UPON),
            ME.targets(BEARS),
            Resolve,
            ME.casts(names::EPHEMERATE),
            Resolve,
            ME.passes(),
            // Its only legal target is its caster's own creature.
            THEM.casts(SWORDS),
            THEM.controls(ELVES, 0),
            ME.controls(GUARDIAN, 1),
        ]),
];

/// Casts Hundred-Battle Veteran from its owner's graveyard, its only casting option.
const FROM_GRAVEYARD: Action = Action::Cast {
    player: P0,
    card: VETERAN,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

/// "Three or more different kinds of counters among creatures you control", and "You may cast
/// this card from your graveyard. If you do, it enters with a finality counter on it."
pub const KINDS_OF_COUNTERS: &[Scenario] = &[
    Scenario::new("three kinds of counters on three creatures are three kinds")
        .interaction(&[ELVES])
        .permanents(
            P0,
            &[
                Permanent::new(VETERAN),
                Permanent::new(BEARS).counters(CounterKind::PlusOne, 1),
                Permanent::new(ELVES).counters(CounterKind::Flying, 1),
                Permanent::new(GIANT).counters(CounterKind::Vigilance, 2),
            ],
        )
        .actions(&[ME.pt(VETERAN, 6, 6)]),
    Scenario::new("three creatures with two kinds of counters have two kinds")
        .interaction(&[ELVES])
        .permanents(
            P0,
            &[
                Permanent::new(VETERAN),
                Permanent::new(BEARS).counters(CounterKind::PlusOne, 1),
                Permanent::new(ELVES).counters(CounterKind::Vigilance, 1),
                Permanent::new(GIANT).counters(CounterKind::Vigilance, 1),
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(BEARS).counters(CounterKind::Flying, 1)],
        )
        .actions(&[ME.pt(VETERAN, 4, 2)]),
    Scenario::new("a creature cast from the graveyard enters with a finality counter")
        .interaction(&[TERMINATE])
        .battlefield(
            P0,
            &[
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
            ],
        )
        .graveyard(P0, &[VETERAN])
        .hand(P0, &[TERMINATE])
        .actions(&[
            FROM_GRAVEYARD,
            Resolve,
            ME.counters(VETERAN, CounterKind::Finality, 1),
            ME.casts(TERMINATE),
            Resolve,
            ME.has(Zone::Exile, VETERAN, 1),
        ]),
    Scenario::new("a creature cast from the hand enters with no finality counter")
        .battlefield(
            P0,
            &[names::SWAMP, names::SWAMP, names::SWAMP, names::SWAMP],
        )
        .hand(P0, &[VETERAN])
        .actions(&[
            ME.casts(VETERAN),
            Resolve,
            ME.counters(VETERAN, CounterKind::Finality, 0),
        ]),
    Scenario::new("a countered spell cast from the graveyard goes back there")
        .battlefield(
            P0,
            &[names::SWAMP, names::SWAMP, names::SWAMP, names::SWAMP],
        )
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .graveyard(P0, &[VETERAN])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            FROM_GRAVEYARD,
            THEM.casts(names::COUNTERSPELL),
            ME.has(Zone::Graveyard, VETERAN, 1),
        ]),
    Scenario::new("two finality counters exile a creature once, though it has no abilities")
        .interaction(&[names::HUMILITY, TERMINATE])
        .permanents(
            P0,
            &[
                Permanent::new(VETERAN).counters(CounterKind::Finality, 2),
                Permanent::new(names::HUMILITY),
                Permanent::new(names::SWAMP),
                Permanent::new(names::MOUNTAIN),
            ],
        )
        .hand(P0, &[TERMINATE])
        .actions(&[
            ME.casts(TERMINATE),
            Resolve,
            ME.has(Zone::Exile, VETERAN, 1),
        ]),
    Scenario::new("a creature with a finality counter returns to its owner's hand")
        .interaction(&[names::UNSUMMON])
        .permanents(
            P0,
            &[
                Permanent::new(VETERAN).counters(CounterKind::Finality, 1),
                Permanent::new(names::ISLAND),
            ],
        )
        .hand(P0, &[names::UNSUMMON])
        .actions(&[
            ME.casts(names::UNSUMMON),
            Resolve,
            ME.has(Zone::Hand, VETERAN, 1),
        ]),
];

/// "Creatures with power less than this creature's power can't block it."
pub const WEAKER_CREATURES_CANT_BLOCK: &[Scenario] = &[
    Scenario::new("a creature with the attacker's power can block it and a weaker one can't")
        .interaction(&[ELVES])
        .battlefield(P0, &[BREAKER])
        .battlefield(P1, &[ELVES, BEARS, GIANT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BREAKER),
            THEM.deciding(DecisionKind::Blocker, 3),
        ]),
    Scenario::new("a creature with a counter raises the power that a blocker needs")
        .interaction(&[ELVES])
        .permanents(
            P0,
            &[
                Permanent::new(BREAKER),
                Permanent::new(ELVES)
                    .counters(CounterKind::Vigilance, 1)
                    .tapped(),
            ],
        )
        .battlefield(P1, &[ELVES, BEARS, GIANT])
        .actions(&[
            ME.pt(BREAKER, 3, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BREAKER),
            THEM.deciding(DecisionKind::Blocker, 2),
        ]),
    Scenario::new(
        "a counter on an artifact or on an opponent's creature is not one on your creature",
    )
    .interaction(&[names::CHALICE_OF_THE_VOID])
    .permanents(
        P0,
        &[
            Permanent::new(BREAKER),
            Permanent::new(names::CHALICE_OF_THE_VOID).counters(CounterKind::Charge, 5),
        ],
    )
    .permanents(
        P1,
        &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 1)],
    )
    .actions(&[ME.pt(BREAKER, 2, 1)]),
    Scenario::new("a creature stays blocked when its power grows past its blocker's")
        .interaction(&[names::GIANT_GROWTH])
        .battlefield(P0, &[BREAKER, names::FOREST])
        .hand(P0, &[names::GIANT_GROWTH])
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BREAKER),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            ME.casts(names::GIANT_GROWTH),
            ME.targets(BREAKER),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.controls(BEARS, 0),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ZURGO, CANT_BE_SACRIFICED),
    (GUARDIAN, HEXPROOF_UNTIL_IT_DEALS_DAMAGE),
    (VETERAN, KINDS_OF_COUNTERS),
    (BREAKER, WEAKER_CREATURES_CANT_BLOCK),
];
