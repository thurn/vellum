//! Cards that act on a group they just milled, exiled, revealed or saw sacrificed: "put into
//! graveyards this way", "from among them", "that card"
//! ([CR 608.2c](https://yawgatog.com/resources/magic-rules/#R6082c)): "The controller of the
//! spell or ability follows its instructions in the order written."

use vellum_card::{CounterKind, DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{Action, ME, Permanent, Pick, Resolve, THEM, advance_to, stack};

use crate::{names, props::Prop};

const MACE: &str = names::NAZGUL_BATTLE_MACE;
const GERALF: &str = names::STITCHER_GERALF;
const SUMMONS: &str = names::SUMMONS_OF_SARUMAN;
const SQUALL: &str = names::SORCEROUS_SQUALL;
const YENNETT: &str = names::YENNETT_CRYPTIC_SOVEREIGN;
const GILRAEN: &str = names::GILRAEN_DUNEDAIN_PROTECTOR;
const DARETTI: &str = names::DARETTI_SCRAP_SAVANT;
const WAKE: &str = names::WAKE_THE_DEAD;
const GAZE: &str = names::LIDLESS_GAZE;
const BEARS: &str = names::GRIZZLY_BEARS;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const BOLT: &str = names::LIGHTNING_BOLT;
const RING: &str = Prop::Artifact;
const BARTER: &str = names::BARTER_IN_BLOOD;
const TITAN: &str = names::GRAVE_TITAN;
const ZOMBIE: &str = "Zombie Token";

/// The equipped Bears attack, so the defending player sacrifices the one permanent they have.
const fn annihilated(name: &'static str, life: i16) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[MACE, BEARS, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[RING])
        .life(P1, life)
}

const EQUIP_AND_ATTACK: [Action; 5] = [
    ME.activates(MACE, 1),
    Resolve,
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
];

const fn then(rest: &[Action; 5]) -> [Action; 10] {
    let mut all = [Resolve; 10];
    let mut i = 0;
    while i < 5 {
        all[i] = EQUIP_AND_ATTACK[i];
        all[i + 5] = rest[i];
        i += 1;
    }
    all
}

const PAID: [Action; 10] = then(&[
    Resolve,
    Resolve,
    THEM.yes(),
    // 3 life and 2 combat damage.
    THEM.life(15),
    THEM.has(Zone::Graveyard, RING, 1),
]);

const UNPAID: [Action; 10] = then(&[
    Resolve,
    Resolve,
    THEM.no(),
    THEM.life(18),
    ME.controls(RING, 1),
]);

const NO_LIFE_TO_PAY: [Action; 10] = then(&[
    Resolve,
    Resolve,
    THEM.life(2),
    THEM.has(Zone::Graveyard, RING, 0),
    ME.controls(RING, 1),
]);

const MACE_SCENARIOS: &[Scenario] = &[
    annihilated(
        "Nazgul Battle-Mace leaves a card in the graveyard for 3 life",
        20,
    )
    .actions(&PAID),
    annihilated(
        "Nazgul Battle-Mace takes a sacrificed card when no life is paid",
        20,
    )
    .actions(&UNPAID),
    annihilated("Nazgul Battle-Mace asks nothing of a player with 2 life", 2)
        .actions(&NO_LIFE_TO_PAY),
    Scenario::new("Nazgul Battle-Mace ignores a sacrificed token")
        .interaction(&[TITAN])
        .battlefield(P0, &[MACE, BEARS, SWAMP, SWAMP, SWAMP])
        .permanents(P1, &[Permanent::token(ZOMBIE)])
        .hand(P1, &[TITAN])
        .actions(&then(&[
            Resolve,
            THEM.controls(ZOMBIE, 0),
            ME.controls(ZOMBIE, 0),
            stack(0),
            stack(0),
        ])),
    Scenario::new("Nazgul Battle-Mace sees each of two creatures sacrificed at once")
        .interaction(&[BARTER])
        .battlefield(
            P0,
            &[MACE, BEARS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
        )
        .battlefield(P1, &[BEARS, BEARS])
        .hand(P0, &[BARTER])
        .actions(&[
            ME.activates(MACE, 1),
            Resolve,
            ME.casts(BARTER),
            Resolve,
            Resolve,
            THEM.no(),
            Resolve,
            THEM.no(),
            ME.controls(BEARS, 2),
        ]),
];

const GERALF_SCENARIOS: &[Scenario] = &[
    Scenario::new("Stitcher Geralf exiles two creature cards of the two mills")
        .battlefield(P0, &[GERALF, ISLAND, ISLAND, ISLAND])
        .library(P0, &[BEARS, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[Prop::Vanilla, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(GERALF, 0),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(Prop::Vanilla),
            ME.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, Prop::Vanilla, 1),
            ME.token_pt("Zombie Token", 4, 4),
        ]),
    Scenario::new("Stitcher Geralf with empty libraries makes a 0/0 that dies")
        .battlefield(P0, &[GERALF, ISLAND, ISLAND, ISLAND])
        .library(P0, &[])
        .library(P1, &[])
        .actions(&[
            ME.activates(GERALF, 0),
            Resolve,
            ME.controls("Zombie Token", 0),
        ]),
    Scenario::new("Stitcher Geralf mills all three players")
        .seats(3)
        .battlefield(P0, &[GERALF, ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[BEARS, ISLAND, ISLAND, ISLAND])
        .library(P2, &[Prop::Vanilla, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(GERALF, 0),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(Prop::Vanilla),
            ME.token_pt("Zombie Token", 4, 4),
        ]),
];

const SUMMONS_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Summons of Saruman casts a milled instant of mana value X or less")
            .interaction(&[BOLT])
            .battlefield(P0, &[ISLAND, MOUNTAIN, ISLAND, ISLAND])
            .hand(P0, &[SUMMONS])
            .library(P0, &[BOLT, BEARS, ISLAND, ISLAND])
            .actions(&[
                ME.casts(SUMMONS),
                ME.x(2),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.controls("Orc Army Token", 1),
            ]),
    ];

const SQUALL_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Sorcerous Squall casts an opponent's instant and exiles it")
            .interaction(&[BOLT])
            .battlefield(P0, &[ISLAND; 9])
            .hand(P0, &[SQUALL])
            .library(
                P1,
                &[
                    BOLT, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                ],
            )
            .actions(&[
                ME.casts(SQUALL),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                THEM.has(Zone::Exile, BOLT, 1),
            ]),
    ];

const fn yennett(name: &'static str, top: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, &[YENNETT])
        .library(P0, top)
}

const YENNETT_SCENARIOS: &[Scenario] = &[
    yennett("Yennett casts a revealed card of odd mana value", &[BOLT])
        .interaction(&[BOLT])
        .actions(&[
            ME.attacks_with(YENNETT),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Hand, BOLT, 0),
        ]),
    yennett(
        "Yennett draws the odd card its controller declines",
        &[BOLT],
    )
    .interaction(&[BOLT])
    .actions(&[
        ME.attacks_with(YENNETT),
        Resolve,
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        ME.has(Zone::Hand, BOLT, 1),
    ]),
    yennett("Yennett draws a card of even mana value", &[BEARS]).actions(&[
        ME.attacks_with(YENNETT),
        Resolve,
        ME.has(Zone::Hand, BEARS, 1),
    ]),
];

const fn gilraen(name: &'static str, others: &'static [Permanent]) -> Scenario {
    Scenario::new(name).permanents(P0, others)
}

const GILRAEN_SCENARIOS: &[Scenario] = &[
    gilraen(
        "Gilraen returns the creature at once",
        &[
            Permanent::new(GILRAEN),
            Permanent::new(BEARS),
            Permanent::new(SWAMP),
            Permanent::new(SWAMP),
        ],
    )
    .actions(&[
        ME.activates(GILRAEN, 0),
        Resolve,
        ME.yes(),
        ME.controls(BEARS, 1),
        advance_to(1, TurnStep::End),
        stack(0),
    ]),
    gilraen(
        "Gilraen returns a declined creature at the end step with two counters",
        &[
            Permanent::new(GILRAEN),
            Permanent::new(BEARS),
            Permanent::new(SWAMP),
            Permanent::new(SWAMP),
        ],
    )
    .actions(&[
        ME.activates(GILRAEN, 0),
        Resolve,
        ME.no(),
        ME.controls(BEARS, 0),
        advance_to(1, TurnStep::End),
        Resolve,
        ME.counters(BEARS, CounterKind::Vigilance, 1),
        ME.counters(BEARS, CounterKind::Lifelink, 1),
    ]),
];

const DARETTI_SCENARIOS: &[Scenario] = &[Scenario::new("Daretti discards two cards and draws two")
    .interaction(&[BOLT])
    .battlefield(P0, &[DARETTI])
    .hand(P0, &[BEARS, BEARS])
    .library(P0, &[BOLT, BOLT])
    .actions(&[
        ME.activates(DARETTI, 0),
        Resolve,
        ME.picks_up_to(BEARS),
        ME.picks_up_to(BEARS),
        ME.has(Zone::Hand, BOLT, 2),
        ME.has(Zone::Graveyard, BEARS, 2),
    ])];

const WAKE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Wake the Dead's creatures are sacrificed at the next end step")
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
            .hand(P0, &[WAKE])
            .graveyard(P0, &[BEARS])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.casts(WAKE),
                ME.x(1),
                ME.controls(BEARS, 1),
                advance_to(2, TurnStep::End),
                Resolve,
                ME.controls(BEARS, 0),
                ME.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];

const GAZE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Lidless Gaze lets its caster play both exiled cards with mana of any type")
            .interaction(&[])
            .battlefield(
                P0,
                &[SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
            )
            .hand(P0, &[GAZE])
            .library(P0, &[ISLAND, SWAMP])
            .library(P1, &[BEARS, SWAMP])
            .actions(&[
                ME.casts(GAZE),
                Resolve,
                ME.casts(BEARS),
                Resolve,
                ME.plays(ISLAND),
                ME.controls(BEARS, 1),
                ME.controls(ISLAND, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MACE, MACE_SCENARIOS),
    (GERALF, GERALF_SCENARIOS),
    (SUMMONS, SUMMONS_SCENARIOS),
    (SQUALL, SQUALL_SCENARIOS),
    (YENNETT, YENNETT_SCENARIOS),
    (GILRAEN, GILRAEN_SCENARIOS),
    (DARETTI, DARETTI_SCENARIOS),
    (WAKE, WAKE_SCENARIOS),
    (GAZE, GAZE_SCENARIOS),
];
