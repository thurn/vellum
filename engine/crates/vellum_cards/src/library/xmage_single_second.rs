//! Interactions translated from XMage's single card tests, sets ACR to C18, second part.

use crate::names;
use vellum_card::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Pick, Scenario};
use vellum_scenario_types::SnapshotRef;

const ANOINTED_PROCESSION: &[Scenario] =
    &[
        Scenario::new("Anointed Procession doubles the token an embalmed Sacred Cat makes")
            .interaction(&[names::SACRED_CAT])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::ANOINTED_PROCESSION,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                    names::PLAINS,
                ],
            )
            .graveyard(P0, &[names::SACRED_CAT])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::activate(P0, names::SACRED_CAT, 0),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: names::SACRED_CAT,
                    count: 2,
                }),
            ]),
    ];

const BONTU_THE_GLORIFIED: &[Scenario] =
    &[
        Scenario::new("a Bontu the Glorified destroyed by Terror comes back and attacks")
            .interaction(&[names::TERROR])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(
                P0,
                &[
                    names::BONTU_THE_GLORIFIED,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::SWAMP,
                    names::GRIZZLY_BEARS,
                ],
            )
            .hand(P0, &[names::TERROR])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::cast(P0, names::TERROR),
                Action::pass(P0),
                Action::choose(P0, DecisionKind::Attacker, names::BONTU_THE_GLORIFIED),
                Action::pass(P1),
                Action::pass(P1),
                Action::pass(P0),
                Action::pass(P0),
                Action::pass(P1),
                Action::AdvanceTo {
                    turn: 4,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Life {
                    player: P1,
                    life: 16,
                }),
            ]),
    ];

const HEART_PIERCER_MANTICORE: &[Scenario] = &[
    Scenario::new("a Heart-Piercer Manticore deals a sacrificed creature's power with Glorious Anthem counted")
        .interaction(&[names::GLORIOUS_ANTHEM])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::GRIZZLY_BEARS, names::GLORIOUS_ANTHEM])
    .hand(P0, &[names::HEART_PIERCER_MANTICORE])
    .library(P0, &[names::ISLAND; 20])
    .library(P1, &[names::ISLAND; 20])
    .actions(&[
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::cast(P0, names::HEART_PIERCER_MANTICORE),
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
        Action::assert(Assertion::Life { player: P1, life: 17 }),
    ]),
    Scenario::new("a Heart-Piercer Manticore deals a sacrificed creature's power with Giant Growth counted")
        .interaction(&[names::GIANT_GROWTH])
    .seed(0)
    .at(1, P0, TurnStep::Upkeep)
    .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN, names::FOREST, names::GRIZZLY_BEARS])
    .hand(P0, &[names::HEART_PIERCER_MANTICORE, names::GIANT_GROWTH])
    .library(P0, &[names::ISLAND; 20])
    .library(P1, &[names::ISLAND; 20])
    .actions(&[
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, names::GIANT_GROWTH),
        Action::pass(P0),
        Action::answer(P0, DecisionKind::Attacker, Pick::Done),
        Action::cast(P0, names::HEART_PIERCER_MANTICORE),
        Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
        Action::assert(Assertion::Life { player: P1, life: 15 }),
    ]),
];

const INSULT_INJURY: &[Scenario] = &[Scenario::new(
    "Insult doubles a later Lightning Bolt's damage and Injury is cast from the graveyard",
)
.interaction(&[names::LIGHTNING_BOLT])
.seed(0)
.at(1, P0, TurnStep::Upkeep)
.battlefield(
    P0,
    &[
        names::GRIZZLY_BEARS,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
    ],
)
.hand(
    P0,
    &[
        names::LIGHTNING_BOLT,
        names::LIGHTNING_BOLT,
        names::INSULT_INJURY,
    ],
)
.library(P0, &[names::ISLAND; 20])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P1),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P1),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::cast(P0, names::INSULT_INJURY),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::choose(P0, DecisionKind::Attacker, names::GRIZZLY_BEARS),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P1 }),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P1),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P1),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::pass(P1),
    Action::AdvanceTo {
        turn: 4,
        step: TurnStep::End,
    },
    Action::assert(Assertion::Life {
        player: P0,
        life: 17,
    }),
    Action::assert(Assertion::Life {
        player: P1,
        life: 10,
    }),
])];

const NEW_PERSPECTIVES: &[Scenario] = &[Scenario::new(
    "New Perspectives does not make cycling Flame Jet free with fewer than seven cards",
)
.interaction(&[names::FLAME_JET, names::RELIQUARY_TOWER])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::ISLAND,
        names::RELIQUARY_TOWER,
    ],
)
.hand(P0, &[names::NEW_PERSPECTIVES, names::FLAME_JET])
.library(P0, &[names::ISLAND; 20])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::cast(P0, names::NEW_PERSPECTIVES),
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::ActivationAvailable {
        player: P0,
        card: names::FLAME_JET,
        available: false,
    }),
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::EndOfCombat,
    },
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::NEW_PERSPECTIVES,
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::FLAME_JET),
        count: 0,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Hand,
        card: Some(names::FLAME_JET),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Hand,
        card: None,
        count: 4,
    }),
])];

const BANEWASP_AFFLICTION: &[Scenario] = &[Scenario::new(
    "Banewasp Affliction makes the dead creature's controller lose life when Murder destroys it",
)
.interaction(&[names::MURDER])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
    ],
)
.hand(P0, &[names::BANEWASP_AFFLICTION, names::MURDER])
.library(P0, &[names::ISLAND; 20])
.battlefield(P1, &[names::WALKING_CORPSE])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::cast(P0, names::BANEWASP_AFFLICTION),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::cast(P0, names::MURDER),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::End,
    },
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::MURDER),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Graveyard,
        card: Some(names::BANEWASP_AFFLICTION),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Graveyard,
        card: Some(names::WALKING_CORPSE),
        count: 1,
    }),
    Action::assert(Assertion::Life {
        player: P0,
        life: 20,
    }),
    Action::assert(Assertion::Life {
        player: P1,
        life: 18,
    }),
])];

const DEATH_BARON: &[Scenario] =
    &[
        Scenario::new("Death Baron pumps itself once Amoeboid Changeling makes it a Skeleton")
            .interaction(&[names::AMOEBOID_CHANGELING])
            .seed(0)
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[names::DEATH_BARON, names::AMOEBOID_CHANGELING])
            .library(P0, &[names::ISLAND; 20])
            .library(P1, &[names::ISLAND; 20])
            .actions(&[
                Action::activate(P0, names::AMOEBOID_CHANGELING, 0),
                Action::choose(P0, DecisionKind::Target, names::DEATH_BARON),
                Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                Action::AdvanceTo {
                    turn: 1,
                    step: TurnStep::PostcombatMain,
                },
                Action::assert(Assertion::Pt {
                    player: P0,
                    card: names::DEATH_BARON,
                    token: false,
                    power: 3,
                    toughness: 3,
                }),
                Action::assert(Assertion::PermanentState {
                    object: SnapshotRef {
                        zone: Zone::Battlefield,
                        player: P0,
                        name: Some(names::DEATH_BARON),
                        index: 0,
                    },
                    state: vellum_scenario_types::PermanentState {
                        colors: vellum_card::Colors(4),
                        types: vellum_card::Types(4),
                        subtypes: vellum_card::Subtypes([0, 0, 0, 0, 0, 0, 0, 0, 0]),
                        all_creature_types: true,
                        keywords: vellum_card::Keywords(8388608),
                        damage: 0,
                        attached_to: None,
                        enchanted_player: None,
                        pt: Some((3, 3)),
                    },
                }),
            ]),
    ];

const SCARAB_OF_THE_UNSEEN: &[Scenario] = &[Scenario::new(
    "Scarab of the Unseen returns Holy Strength and Unholy Strength to their owners' hands",
)
.interaction(&[names::HOLY_STRENGTH, names::UNHOLY_STRENGTH])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[
        names::SCARAB_OF_THE_UNSEEN,
        names::PLAINS,
        names::GRIZZLY_BEARS,
    ],
)
.hand(P0, &[names::HOLY_STRENGTH])
.library(P0, &[names::ISLAND; 20])
.battlefield(P1, &[names::SWAMP])
.hand(P1, &[names::UNHOLY_STRENGTH])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::cast(P0, names::HOLY_STRENGTH),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::cast(P1, names::UNHOLY_STRENGTH),
    Action::pass(P0),
    Action::pass(P1),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P1),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::activate(P0, names::SCARAB_OF_THE_UNSEEN, 0),
    Action::choose(P0, DecisionKind::Target, names::GRIZZLY_BEARS),
    Action::pass(P0),
    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
    Action::pass(P0),
    Action::AdvanceTo {
        turn: 3,
        step: TurnStep::End,
    },
    Action::assert(Assertion::Count {
        player: P0,
        zone: Zone::Hand,
        card: Some(names::HOLY_STRENGTH),
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Hand,
        card: Some(names::UNHOLY_STRENGTH),
        count: 1,
    }),
    Action::assert(Assertion::Pt {
        player: P0,
        card: names::GRIZZLY_BEARS,
        token: false,
        power: 2,
        toughness: 2,
    }),
])];

const SOLDEVI_SENTRY: &[Scenario] = &[Scenario::new(
    "Soldevi Sentry regenerates from Doom Blade and lets the chosen opponent draw",
)
.interaction(&[names::DOOM_BLADE])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[
        names::SOLDEVI_SENTRY,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
    ],
)
.hand(P0, &[names::DOOM_BLADE])
.library(P0, &[names::ISLAND; 20])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::activate(P0, names::SOLDEVI_SENTRY, 0),
    Action::pass(P0),
    Action::pass(P0),
    Action::pass(P0),
    Action::cast(P0, names::DOOM_BLADE),
    Action::answer(P1, DecisionKind::YesNo, Pick::Yes),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Controls {
        player: P0,
        card: names::SOLDEVI_SENTRY,
        count: 1,
    }),
    Action::assert(Assertion::Tapped {
        player: P0,
        card: names::SOLDEVI_SENTRY,
        count: 1,
    }),
    Action::assert(Assertion::Count {
        player: P1,
        zone: Zone::Hand,
        card: None,
        count: 1,
    }),
])];

const ALI_FROM_CAIRO: &[Scenario] = &[Scenario::new(
    "Ali from Cairo keeps Lightning Bolts from reducing its controller below 1 life",
)
.interaction(&[names::LIGHTNING_BOLT, names::SOULFIRE_GRAND_MASTER])
.seed(0)
.at(1, P0, TurnStep::PrecombatMain)
.battlefield(
    P0,
    &[
        names::ALI_FROM_CAIRO,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::MOUNTAIN,
    ],
)
.hand(
    P0,
    &[
        names::LIGHTNING_BOLT,
        names::LIGHTNING_BOLT,
        names::LIGHTNING_BOLT,
        names::LIGHTNING_BOLT,
        names::LIGHTNING_BOLT,
        names::LIGHTNING_BOLT,
        names::LIGHTNING_BOLT,
    ],
)
.library(P0, &[names::ISLAND; 20])
.battlefield(P1, &[names::SOULFIRE_GRAND_MASTER, names::MOUNTAIN])
.hand(P1, &[names::LIGHTNING_BOLT])
.library(P1, &[names::ISLAND; 20])
.actions(&[
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::cast(P0, names::LIGHTNING_BOLT),
    Action::answer(P0, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::cast(P1, names::LIGHTNING_BOLT),
    Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
    Action::AdvanceTo {
        turn: 1,
        step: TurnStep::BeginningOfCombat,
    },
    Action::assert(Assertion::Life {
        player: P0,
        life: 1,
    }),
    Action::assert(Assertion::Life {
        player: P1,
        life: 23,
    }),
])];

/// Each card with the scenarios it is the subject of.
pub(super) const BY_CARD: &[(&str, &[Scenario])] = &[
    (names::ANOINTED_PROCESSION, ANOINTED_PROCESSION),
    (names::BONTU_THE_GLORIFIED, BONTU_THE_GLORIFIED),
    (names::HEART_PIERCER_MANTICORE, HEART_PIERCER_MANTICORE),
    (names::INSULT_INJURY, INSULT_INJURY),
    (names::NEW_PERSPECTIVES, NEW_PERSPECTIVES),
    (names::BANEWASP_AFFLICTION, BANEWASP_AFFLICTION),
    (names::DEATH_BARON, DEATH_BARON),
    (names::SCARAB_OF_THE_UNSEEN, SCARAB_OF_THE_UNSEEN),
    (names::SOLDEVI_SENTRY, SOLDEVI_SENTRY),
    (names::ALI_FROM_CAIRO, ALI_FROM_CAIRO),
];
