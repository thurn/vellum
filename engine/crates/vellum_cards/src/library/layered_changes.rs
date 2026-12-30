//! Color, type and ability changes applied in layer order ([CR 613.1](https://yawgatog.com/resources/magic-rules/#R6131)):
//! a land type that replaces what a permanent was ([CR 305.7](https://yawgatog.com/resources/magic-rules/#R3057)),
//! landwalk and first strike taken away, a permanent that becomes a creature, and a threshold read
//! after a token is created.

use vellum_card::{Colors, Subtype};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const HAMMERHEIM: &str = names::HAMMERHEIM;
const URBORG: &str = names::URBORG;
const SONG: &str = names::SONG_OF_THE_DRYADS;
const CACOPHONY: &str = names::CACOPHONY_UNLEASHED;
const FLAYER: &str = names::FLAYER_OF_LOYALTIES;
const RUKARUMEL: &str = names::RUKARUMEL_BIOLOGIST;
const SPARKSHAPER: &str = names::SPARKSHAPER_VISIONARY;
const PUPPETEERS: &str = names::SHADOW_PUPPETEERS;
const ARAGORN: &str = names::ARAGORN_HORNBURG_HERO;
const NAZGUL: &str = names::LORD_OF_THE_NAZGUL;
/// A 3/3 with swampwalk.
const WRAITH: &str = names::BOG_WRAITH;
/// A creature with legendary landwalk, which no keyword names.
const AYUMI: &str = names::AYUMI_THE_LAST_VISITOR;
const ANGEL: &str = names::SERRA_ANGEL;
const JACE: &str = names::JACE_BELEREN;
const SHOCK: &str = names::SHOCK;
/// "The Ring tempts you. Draw a card."
const ESCAPE: &str = names::BIRTHDAY_ESCAPE;
const PINGER: &str = names::PRODIGAL_SORCERER;
const BOOTS: &str = names::TRAILBLAZERS_BOOTS;
const GLOVES: &str = names::VECTIS_GLOVES;
/// An artifact land.
const SEAT: &str = names::SEAT_OF_THE_SYNOD;
/// A 3/3 that deals 3 damage to each creature and each player as it dies.
const PHOENIX: &str = names::MAGMA_PHOENIX;
const BOLT: &str = names::LIGHTNING_BOLT;
const BEARS: &str = props::GREEN_CREATURE.card;
const BLOCKER: &str = props::VANILLA.card;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const WASTES: &str = names::WASTES;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;

const HAMMERHEIM_SCENARIOS: &[Scenario] = &[
    Scenario::new("Nonbasic landwalk an Equipment gives is lost")
        .interaction(&[BOOTS])
        .battlefield(P0, &[BEARS, BOOTS, FOREST, FOREST])
        .battlefield(P1, &[HAMMERHEIM, WASTES, BLOCKER])
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.activates(BOOTS, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(BEARS),
            THEM.activates(HAMMERHEIM, 1),
            THEM.targets(BEARS),
            THEM.chooses(DecisionKind::Blocker, BLOCKER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("Artifact landwalk an Equipment gives is lost")
        .interaction(&[GLOVES, SEAT])
        .battlefield(P0, &[BEARS, GLOVES, FOREST, FOREST])
        .battlefield(P1, &[HAMMERHEIM, SEAT, BLOCKER])
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.activates(GLOVES, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(BEARS),
            THEM.activates(HAMMERHEIM, 1),
            THEM.targets(BEARS),
            THEM.chooses(DecisionKind::Blocker, BLOCKER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("An Equipment attached afterwards gives its landwalk again")
        .interaction(&[BOOTS])
        .battlefield(P0, &[BEARS, BOOTS, FOREST, FOREST])
        .battlefield(P1, &[HAMMERHEIM, BLOCKER])
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.passes(),
            THEM.activates(HAMMERHEIM, 1),
            THEM.targets(BEARS),
            ME.activates(BOOTS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("A swampwalker that lost its landwalk is blocked by a Swamp's controller")
        .interaction(&[WRAITH])
        .battlefield(P0, &[WRAITH])
        .battlefield(P1, &[HAMMERHEIM, SWAMP, BLOCKER])
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(WRAITH),
            THEM.activates(HAMMERHEIM, 1),
            THEM.targets(WRAITH),
            THEM.chooses(DecisionKind::Blocker, BLOCKER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    Scenario::new("Legendary landwalk, which is no keyword, is lost too")
        .interaction(&[AYUMI])
        .battlefield(P0, &[AYUMI])
        .battlefield(P1, &[HAMMERHEIM, BLOCKER])
        .library(P0, &[ISLAND])
        .library(P1, &[ISLAND])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(AYUMI),
            THEM.activates(HAMMERHEIM, 1),
            THEM.targets(AYUMI),
            THEM.chooses(DecisionKind::Blocker, BLOCKER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
];

const URBORG_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Urborg takes swampwalk, so the creature can be blocked")
            .interaction(&[WRAITH])
            .battlefield(P0, &[WRAITH])
            .battlefield(P1, &[URBORG, SWAMP, BLOCKER])
            .library(P0, &[ISLAND])
            .library(P1, &[ISLAND])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(WRAITH),
                THEM.activates(URBORG, 1),
                THEM.targets(WRAITH),
                Resolve,
                THEM.chooses_form(1),
                THEM.chooses(DecisionKind::Blocker, BLOCKER),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(20),
            ]),
    ];

const SONG_SCENARIOS: &[Scenario] = &[
    Scenario::new("An enchanted Angel is only a colorless Forest land")
        .interaction(&[ANGEL])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[ANGEL])
        .hand(P0, &[SONG])
        .actions(&[
            ME.casts(SONG),
            ME.targets(ANGEL),
            Resolve,
            THEM.creature(ANGEL, false),
            THEM.has_subtype(ANGEL, Subtype::Forest, true),
            THEM.has_subtype(ANGEL, Subtype::Angel, false),
            THEM.colored(Zone::Battlefield, ANGEL, Colors::NONE),
        ]),
    Scenario::new("An enchanted land loses the ability its text gave it")
        .interaction(&[HAMMERHEIM])
        .battlefield(P0, &[FOREST, FOREST, FOREST])
        .battlefield(P1, &[HAMMERHEIM, BLOCKER])
        .hand(P0, &[SONG])
        .actions(&[
            ME.casts(SONG),
            ME.targets(HAMMERHEIM),
            Resolve,
            THEM.has_subtype(HAMMERHEIM, Subtype::Forest, true),
            ME.passes(),
            THEM.can_activate(HAMMERHEIM, false),
        ]),
];

const CACOPHONY_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Cast, it destroys the creatures and becomes a 6/6 until the turn ends")
            .battlefield(P0, &[SWAMP; 7])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[CACOPHONY])
            .library(P0, &[ISLAND; 2])
            .library(P1, &[ISLAND; 2])
            .actions(&[
                ME.casts(CACOPHONY),
                Resolve,
                ME.chooses(DecisionKind::TriggerOrder, CACOPHONY),
                advance_to(1, TurnStep::BeginningOfCombat),
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.creature(CACOPHONY, true),
                ME.pt(CACOPHONY, 6, 6),
                advance_to(2, TurnStep::Upkeep),
                ME.creature(CACOPHONY, false),
            ]),
    ];

const FLAYER_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Casting it takes a creature as a 10/10 until the turn ends")
            .battlefield(P0, &[WASTES; 10])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[FLAYER])
            .library(P0, &[ISLAND; 2])
            .library(P1, &[ISLAND; 2])
            .actions(&[
                ME.casts(FLAYER),
                ME.controls(BEARS, 1),
                ME.pt(BEARS, 10, 10),
                ME.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                THEM.controls(BEARS, 1),
                THEM.pt(BEARS, 2, 2),
            ]),
    ];

const RUKARUMEL_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Nontoken creatures gain the chosen type, opponents' don't")
            .battlefield(
                P0,
                &[
                    PLAINS, ISLAND, SWAMP, MOUNTAIN, FOREST, WASTES, WASTES, WASTES, BEARS,
                ],
            )
            .battlefield(P1, &[BLOCKER])
            .hand(P0, &[RUKARUMEL])
            .library(P0, &[ISLAND; 2])
            .library(P1, &[ISLAND; 2])
            .actions(&[
                ME.casts(RUKARUMEL),
                Resolve,
                ME.chooses_named("Wizard"),
                ME.has_subtype(BEARS, Subtype::Wizard, true),
                ME.has_subtype(RUKARUMEL, Subtype::Human, true),
                ME.has_subtype(RUKARUMEL, Subtype::Wizard, true),
                THEM.has_subtype(BLOCKER, Subtype::Wizard, false),
            ]),
    ];

const SPARKSHAPER_SCENARIOS: &[Scenario] = &[Scenario::new(
    "A planeswalker becomes a Bird creature that still uses its loyalty abilities",
)
.interaction(&[JACE])
.battlefield(P0, &[SPARKSHAPER, JACE])
.library(P0, &[ISLAND; 3])
.library(P1, &[ISLAND; 3])
.actions(&[
    ME.passes(),
    ME.target_count(1),
    ME.creature(JACE, true),
    ME.pt(JACE, 3, 3),
    ME.has_subtype(JACE, Subtype::Bird, true),
    ME.done_attacking(),
    advance_to(1, TurnStep::PostcombatMain),
    ME.can_activate(JACE, true),
])];

const PUPPETEERS_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("An attacking flier may become a 4/4 Dragon until the turn ends")
            .battlefield(P0, &[PUPPETEERS, names::WIND_DRAKE])
            .library(P0, &[ISLAND; 2])
            .library(P1, &[ISLAND; 2])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(names::WIND_DRAKE),
                ME.done_attacking(),
                ME.yes(),
                advance_to(1, TurnStep::PostcombatMain),
                ME.has_subtype(names::WIND_DRAKE, Subtype::Dragon, true),
                ME.pt(names::WIND_DRAKE, 4, 4),
                ME.has_subtype(names::WIND_DRAKE, Subtype::Drake, true),
            ]),
    ];

const ARAGORN_SCENARIOS: &[Scenario] = &[Scenario::new(
    "An attacker is renowned by its first hit and its counters double on the next",
)
.battlefield(P0, &[ARAGORN, BEARS])
.library(P0, &[ISLAND; 4])
.library(P1, &[ISLAND; 4])
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    ME.done_attacking(),
    advance_to(1, TurnStep::PostcombatMain),
    ME.pt(BEARS, 3, 3),
    advance_to(3, TurnStep::BeginningOfCombat),
    ME.passes(),
    ME.attacks_with(BEARS),
    ME.done_attacking(),
    advance_to(3, TurnStep::PostcombatMain),
    ME.pt(BEARS, 4, 4),
])];

const NAZGUL_SCENARIOS: &[Scenario] = &[
    Scenario::new("A Ring-bearer that has died is still a Ring-bearer to a Wraith")
        .interaction(&[ESCAPE, BOLT, PHOENIX])
        .battlefield(P0, &[PHOENIX, ISLAND, MOUNTAIN])
        .battlefield(P1, &[NAZGUL, WRAITH])
        .hand(P0, &[ESCAPE, BOLT])
        .library(P0, &[ISLAND; 2])
        .actions(&[
            ME.casts(ESCAPE),
            Resolve,
            ME.ring_bearer(Some(PHOENIX)),
            ME.casts(BOLT),
            ME.targets(PHOENIX),
            Resolve,
            Resolve,
            ME.life(17),
            THEM.controls(WRAITH, 1),
            THEM.controls(NAZGUL, 1),
        ]),
    Scenario::new("A Ring-bearer's ability can't target a Wraith")
        .interaction(&[ESCAPE, PINGER])
        .battlefield(P0, &[PINGER, ISLAND])
        .battlefield(P1, &[NAZGUL])
        .hand(P0, &[ESCAPE])
        .library(P0, &[ISLAND; 2])
        .actions(&[
            ME.casts(ESCAPE),
            Resolve,
            ME.ring_bearer(Some(PINGER)),
            ME.activates(PINGER, 0),
            // The two players and the Ring-bearer itself, and not the Wraith.
            ME.deciding(DecisionKind::Target, 3),
        ]),
    Scenario::new("The ninth Wraith, once created, makes each Wraith a 9/9")
        .interaction(&[SHOCK])
        .battlefield(
            P0,
            &[
                NAZGUL, WRAITH, WRAITH, WRAITH, WRAITH, WRAITH, WRAITH, WRAITH, MOUNTAIN,
            ],
        )
        .hand(P0, &[SHOCK])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.token_pt("Wraith Token", 9, 9),
            ME.pt(NAZGUL, 9, 9),
        ]),
    Scenario::new("Eight Wraiths after the token stay as they were")
        .interaction(&[SHOCK])
        .battlefield(
            P0,
            &[
                NAZGUL, WRAITH, WRAITH, WRAITH, WRAITH, WRAITH, WRAITH, MOUNTAIN,
            ],
        )
        .hand(P0, &[SHOCK])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.token_pt("Wraith Token", 3, 3),
            ME.pt(NAZGUL, 4, 3),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (HAMMERHEIM, HAMMERHEIM_SCENARIOS),
    (URBORG, URBORG_SCENARIOS),
    (SONG, SONG_SCENARIOS),
    (CACOPHONY, CACOPHONY_SCENARIOS),
    (FLAYER, FLAYER_SCENARIOS),
    (RUKARUMEL, RUKARUMEL_SCENARIOS),
    (SPARKSHAPER, SPARKSHAPER_SCENARIOS),
    (PUPPETEERS, PUPPETEERS_SCENARIOS),
    (ARAGORN, ARAGORN_SCENARIOS),
    (NAZGUL, NAZGUL_SCENARIOS),
];
