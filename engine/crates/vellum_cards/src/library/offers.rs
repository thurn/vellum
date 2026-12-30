//! A free cast or a copy offered at the right step: `StackEffect::CounterOntoBattlefield`,
//! `StackEffect::CopyForPaidTargets`, a free cast measured by a countered spell's mana value,
//! a cast offered by a won clash and one offered by a reflexive ability.

use vellum_card::{TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::names;

const DESERTION: &str = names::DESERTION;
const COUNTERPOINT: &str = names::COUNTERPOINT;
const FEATHER: &str = names::FEATHER_RADIANT_ARBITER;
const MARVO: &str = names::MARVO_DEEP_OPERATIVE;
const VAMPIRE: &str = names::MEMORY_VAMPIRE;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const CLONE: &str = names::CLONE;
const UNSUMMON: &str = names::UNSUMMON;
const ELVES: &str = names::LLANOWAR_ELVES;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;

const DESERTION_SCENARIOS: &[Scenario] = &[
    Scenario::new("Desertion puts a countered creature spell onto its controller's battlefield")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND; 5])
        .hand(P0, &[DESERTION])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(DESERTION),
            ME.controls(BEARS, 1),
            THEM.has(Zone::Graveyard, BEARS, 0),
        ]),
    Scenario::new("Desertion leaves a countered instant in its owner's graveyard")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[BOLT])
        .battlefield(P0, &[ISLAND; 5])
        .hand(P0, &[DESERTION])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(DESERTION),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
    Scenario::new("A creature Desertion puts onto the battlefield chooses as it enters")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[CLONE])
        .battlefield(P0, &[ISLAND; 5])
        .hand(P0, &[DESERTION])
        .battlefield(P1, &[BEARS, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[CLONE])
        .actions(&[
            THEM.casts(CLONE),
            ME.casts(DESERTION),
            ME.picks_up_to(BEARS),
            ME.controls(BEARS, 1),
        ]),
];

const COUNTERPOINT_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Counterpoint casts a spell no greater than the countered one from a graveyard",
)
.at(2, P1, TurnStep::PrecombatMain)
.interaction(&[BOLT])
.battlefield(P0, &[ISLAND, ISLAND, ISLAND, SWAMP, SWAMP])
.hand(P0, &[COUNTERPOINT])
.graveyard(P0, &[BOLT])
.battlefield(P1, &[FOREST, FOREST])
.hand(P1, &[BEARS])
.actions(&[
    THEM.casts(BEARS),
    ME.casts(COUNTERPOINT),
    ME.chooses(DecisionKind::CastOffer, BOLT),
    ME.targets_player(THEM),
    Resolve,
    THEM.has(Zone::Graveyard, BEARS, 1),
])];

const FEATHER_SCENARIOS: &[Scenario] = &[
    Scenario::new("Feather copies a spell aimed at it for each creature paid for")
        .interaction(&[UNSUMMON, ELVES])
        .battlefield(
            P0,
            &[FEATHER, BEARS, ISLAND, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .hand(P0, &[UNSUMMON])
        .battlefield(P1, &[ELVES])
        .actions(&[
            ME.casts(UNSUMMON),
            ME.targets(FEATHER),
            stack(2),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.picks_up_to(ELVES),
            ME.yes(),
            ME.picks(BEARS),
            Resolve,
            Resolve,
            Resolve,
            ME.has(Zone::Hand, BEARS, 1),
            ME.has(Zone::Hand, FEATHER, 1),
            THEM.has(Zone::Hand, ELVES, 1),
        ]),
    Scenario::new("Feather copies nothing when the payment is declined")
        .interaction(&[UNSUMMON])
        .battlefield(P0, &[FEATHER, BEARS, ISLAND, PLAINS, PLAINS])
        .hand(P0, &[UNSUMMON])
        .actions(&[
            ME.casts(UNSUMMON),
            ME.targets(FEATHER),
            stack(2),
            Resolve,
            ME.picks_up_to(BEARS),
            ME.no(),
            Resolve,
            ME.controls(BEARS, 1),
            ME.has(Zone::Hand, FEATHER, 1),
        ]),
];

const MARVO_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Marvo draws and casts a spell after winning a clash")
            .interaction(&[COUNTERPOINT])
            .battlefield(P0, &[MARVO])
            .hand(P0, &[BEARS])
            .library(P0, &[COUNTERPOINT, ISLAND])
            .library(P1, &[ISLAND, ISLAND])
            .actions(&[
                ME.attacks_with(MARVO),
                Resolve,
                ME.yes(),
                THEM.yes(),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                ME.has(Zone::Hand, COUNTERPOINT, 1),
            ]),
    ];

const VAMPIRE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Memory Vampire casts a card from the defending player's graveyard")
            .interaction(&[COUNTERPOINT])
            .battlefield(P0, &[VAMPIRE])
            .graveyard(P0, &[COUNTERPOINT, COUNTERPOINT])
            .graveyard(P1, &[BEARS])
            .library(P1, &[ISLAND; 6])
            .actions(&[
                ME.attacks_with(VAMPIRE),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 }),
                ME.targets_player(THEM),
                Resolve,
                ME.picks_up_to(COUNTERPOINT),
                ME.chooses(DecisionKind::CastOffer, BEARS),
                Resolve,
                ME.controls(BEARS, 1),
                THEM.has(Zone::Graveyard, ISLAND, 4),
            ]),
    ];

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (DESERTION, DESERTION_SCENARIOS),
    (COUNTERPOINT, COUNTERPOINT_SCENARIOS),
    (FEATHER, FEATHER_SCENARIOS),
    (MARVO, MARVO_SCENARIOS),
    (VAMPIRE, VAMPIRE_SCENARIOS),
];
