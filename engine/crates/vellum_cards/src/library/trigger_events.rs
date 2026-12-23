//! Trigger conditions that depend on the event, its cause or the object it names.

use vellum_card::{CounterKind, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names::{
    BALDUVIAN_BEARS as BEARS, BITTER_WORK, BURRENTON_SHIELD_BEARERS as SHIELDS, CRAW_WURM,
    DARK_RITUAL, DEATH_WARD, EPHEMERATE, FATAL_FISSURE, FIRE_LORD_AZULA as AZULA,
    FIRE_LORD_ZUKO as ZUKO, FIRE_SAGES, FIREBENDER_ASCENSION as ASCENSION,
    INKLING_SUMMONING as LESSON, ISLAND, JEONG_JEONG_THE_DESERTER as JEONG, LIGHTNING_BOLT as BOLT,
    MOMENTARY_BLINK as BLINK, MOUNTAIN, PLAINS, SWAMP, SWORDS_TO_PLOWSHARES as SWORDS,
    SYR_VONDAM_SUNSTAR_EXEMPLAR, UNSUMMON, WRATH_OF_GOD as WRATH,
};

const VONDAM: &str = SYR_VONDAM_SUNSTAR_EXEMPLAR;

const DEATH: &[Scenario] =
    &[
        Scenario::new("Only the chosen creature dying this turn causes earthbending")
            .interaction(&[BOLT, FIRE_SAGES])
            .battlefield(P0, &[SWAMP, ISLAND, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[BEARS, FIRE_SAGES])
            .hand(P0, &[FATAL_FISSURE, BOLT, BOLT])
            .actions(&[
                ME.casts(FATAL_FISSURE),
                ME.targets(BEARS),
                Resolve,
                ME.casts(BOLT),
                ME.targets(FIRE_SAGES),
                Resolve,
                stack(0),
                ME.casts(BOLT),
                ME.targets(BEARS),
                Resolve,
                ME.targets(ISLAND),
                Resolve,
                ME.pt(ISLAND, 4, 4),
            ]),
    ];

const NEXT: &[Scenario] = &[
    Scenario::new("Exhaust copies only the next Lesson cast this turn")
        .interaction(&[LESSON])
        .battlefield(
            P0,
            &[
                JEONG, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[LESSON, LESSON])
        .actions(&[
            ME.activates(JEONG, 1),
            Resolve,
            ME.pt(JEONG, 3, 4),
            ME.casts(LESSON),
            stack(2),
            Resolve,
            Resolve,
            Resolve,
            ME.controls("Inkling Token", 2),
            ME.casts(LESSON),
            stack(1),
            Resolve,
            ME.controls("Inkling Token", 3),
        ]),
    Scenario::new("The unused Lesson trigger expires at the end of the turn")
        .interaction(&[LESSON])
        .battlefield(P0, &[JEONG, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[LESSON])
        .actions(&[
            ME.activates(JEONG, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(LESSON),
            stack(1),
            Resolve,
            ME.controls("Inkling Token", 1),
        ]),
];

const WHILE: &[Scenario] = &[
    Scenario::new("Casting a spell before attacking produces no copy")
        .interaction(&[DARK_RITUAL])
        .battlefield(P0, &[AZULA, SWAMP])
        .hand(P0, &[DARK_RITUAL])
        .actions(&[
            ME.casts(DARK_RITUAL),
            stack(1),
            Resolve,
            ME.mana(ManaColor::Black, 3),
        ]),
    Scenario::new("A spell cast while Azula attacks is copied even after she leaves combat")
        .interaction(&[DARK_RITUAL, UNSUMMON, BOLT])
        .battlefield(P0, &[AZULA, SWAMP])
        .battlefield(P1, &[ISLAND, BEARS])
        // The firebending mana lets us respond with Lightning Bolt, so priority
        // stops with Unsummon still on the stack in all three engines.
        .hand(P0, &[DARK_RITUAL, BOLT])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(AZULA),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            ME.casts(DARK_RITUAL),
            ME.passes(),
            THEM.casts(UNSUMMON),
            THEM.targets(AZULA),
            Resolve,
            ME.has(Zone::Hand, AZULA, 1),
            Resolve,
            Resolve,
            Resolve,
            ME.mana(ManaColor::Black, 6),
        ]),
];

const FROM_EXILE: &[Scenario] = &[
    Scenario::new(
        "Rebound triggers once on casting from exile and again on the creature returning",
    )
    .interaction(&[EPHEMERATE])
    .battlefield(P0, &[ZUKO, BEARS, PLAINS])
    .hand(P0, &[EPHEMERATE])
    .actions(&[
        ME.casts(EPHEMERATE),
        ME.targets(BEARS),
        Resolve,
        Resolve,
        ME.pt(ZUKO, 3, 5),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.done_attacking(),
        advance_to(3, TurnStep::Upkeep),
        Resolve,
        ME.chooses(DecisionKind::CastOffer, EPHEMERATE),
        ME.targets(BEARS),
        stack(2),
        Resolve,
        ME.pt(ZUKO, 4, 6),
        Resolve,
        Resolve,
        ME.pt(ZUKO, 5, 7),
        ME.pt(BEARS, 3, 3),
    ]),
    Scenario::new(
        "A creature returning directly from exile gives each friendly creature a counter",
    )
    .interaction(&[BLINK])
    .battlefield(P0, &[ZUKO, BEARS, PLAINS, ISLAND])
    .hand(P0, &[BLINK])
    .actions(&[
        ME.casts(BLINK),
        ME.targets(BEARS),
        Resolve,
        stack(1),
        Resolve,
        ME.pt(BEARS, 3, 3),
        ME.pt(ZUKO, 3, 5),
    ]),
];

const CAUSE: &[Scenario] = &[
    Scenario::new("A copied attack trigger gets a new target and resolves before the original")
        .interaction(&[SHIELDS])
        .permanents(
            P0,
            &[
                Permanent::new(ASCENSION).counters(CounterKind::Quest, 3),
                Permanent::new(SHIELDS),
            ],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SHIELDS),
            ME.targets(SHIELDS),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(2),
            Resolve,
            ME.yes(),
            ME.targets(BEARS),
            Resolve,
            THEM.pt(BEARS, 2, 5),
            ME.pt(SHIELDS, 3, 3),
            Resolve,
            ME.pt(SHIELDS, 3, 6),
        ]),
    Scenario::new("The fourth quest counter lets the attacker’s firebending trigger be copied")
        .interaction(&[FIRE_SAGES])
        .permanents(
            P0,
            &[
                Permanent::new(ASCENSION).counters(CounterKind::Quest, 3),
                Permanent::new(FIRE_SAGES),
            ],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(FIRE_SAGES),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(2),
            Resolve,
            ME.yes(),
            ME.counters(ASCENSION, CounterKind::Quest, 4),
            stack(2),
            Resolve,
            Resolve,
            ME.mana(ManaColor::Red, 2),
        ]),
];

const PLAYER: &[Scenario] = &[
    Scenario::new("Attacking only a planeswalker does not draw a card")
        .battlefield(P0, &[BITTER_WORK, CRAW_WURM])
        .battlefield(P1, &[crate::props::PLANESWALKER.card])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CRAW_WURM),
            ME.chooses(DecisionKind::AttackTarget, crate::props::PLANESWALKER.card),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(0),
            ME.has_cards(Zone::Hand, 0),
        ]),
    Scenario::new("Two large creatures attacking the same player draw just one card")
        .battlefield(P0, &[BITTER_WORK, CRAW_WURM, CRAW_WURM])
        .library(P0, &[ISLAND, MOUNTAIN])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(CRAW_WURM),
            ME.attacks_with(CRAW_WURM),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// "Dies or is put into exile" ([CR 603.10a]): a departure to a graveyard or to exile, and to no
/// other zone, matched as the permanent last was on the battlefield. "While its power is 4 or
/// greater" is asked then too, and never again.
///
/// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
const DIES_OR_EXILED: &[Scenario] = &[
    Scenario::new(
        "A creature that dies and one that is exiled each trigger, and one returned does not",
    )
    .interaction(&[BOLT, SWORDS, UNSUMMON])
    .battlefield(P0, &[VONDAM, BEARS, BEARS, BEARS, MOUNTAIN, PLAINS, ISLAND])
    .hand(P0, &[BOLT, SWORDS, UNSUMMON])
    .actions(&[
        ME.casts(BOLT),
        ME.targets(BEARS),
        Resolve,
        stack(1),
        Resolve,
        ME.pt(VONDAM, 3, 3),
        ME.life(21),
        ME.casts(SWORDS),
        ME.targets(BEARS),
        Resolve,
        stack(1),
        Resolve,
        ME.pt(VONDAM, 4, 4),
        // Swords to Plowshares gives 2 life too.
        ME.life(24),
        ME.casts(UNSUMMON),
        ME.targets(BEARS),
        Resolve,
        stack(0),
        ME.life(24),
    ]),
    Scenario::new("Another creature's death is not its own, whatever its power")
        .interaction(&[BOLT, ASCENSION])
        .permanents(
            P0,
            &[
                Permanent::new(VONDAM).counters(CounterKind::PlusOne, 2),
                Permanent::new(BEARS),
                Permanent::new(MOUNTAIN),
            ],
        )
        .battlefield(P1, &[ASCENSION])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            stack(1),
            Resolve,
            ME.pt(VONDAM, 5, 5),
            THEM.controls(ASCENSION, 1),
        ]),
    Scenario::new("What it destroys can regenerate")
        .interaction(&[SWORDS])
        .permanents(
            P0,
            &[
                Permanent::new(VONDAM).counters(CounterKind::PlusOne, 2),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
            ],
        )
        .battlefield(P1, &[CRAW_WURM, PLAINS])
        // The second instant keeps its owner choosing while an ability is on the stack.
        .hand(P0, &[SWORDS, SWORDS])
        .hand(P1, &[DEATH_WARD])
        .actions(&[
            ME.casts(SWORDS),
            ME.targets(VONDAM),
            Resolve,
            ME.target_count(1),
            ME.passes(),
            THEM.casts(DEATH_WARD),
            Resolve,
            Resolve,
            THEM.controls(CRAW_WURM, 1),
            THEM.tapped(CRAW_WURM, 1),
        ]),
    Scenario::new("Exiled with power 4, it triggers and destroys a permanent")
        .interaction(&[SWORDS])
        .permanents(
            P0,
            &[
                Permanent::new(VONDAM).counters(CounterKind::PlusOne, 2),
                Permanent::new(PLAINS),
            ],
        )
        .battlefield(P1, &[CRAW_WURM])
        .hand(P0, &[SWORDS])
        .actions(&[
            ME.casts(SWORDS),
            ME.targets(VONDAM),
            Resolve,
            ME.target_count(1),
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, CRAW_WURM, 1),
            ME.has(Zone::Exile, VONDAM, 1),
        ]),
    Scenario::new("Creatures that die at once see each other, and power 3 destroys nothing")
        .interaction(&[WRATH, ASCENSION])
        .permanents(
            P0,
            &[
                Permanent::new(VONDAM).counters(CounterKind::PlusOne, 1),
                Permanent::new(BEARS),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
                Permanent::new(PLAINS),
            ],
        )
        .battlefield(P1, &[ASCENSION])
        .hand(P0, &[WRATH])
        .actions(&[
            ME.casts(WRATH),
            Resolve,
            stack(1),
            Resolve,
            ME.life(21),
            THEM.controls(ASCENSION, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FATAL_FISSURE, DEATH),
    (JEONG, NEXT),
    (AZULA, WHILE),
    (ZUKO, FROM_EXILE),
    (ASCENSION, CAUSE),
    (BITTER_WORK, PLAYER),
    (VONDAM, DIES_OR_EXILED),
];
