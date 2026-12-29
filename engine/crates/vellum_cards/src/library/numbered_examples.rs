//! Examples from the Comprehensive Rules about spells, abilities, costs and damage.

use vellum_card::{Colors, CounterKind, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names::{
    ABSOLVER_THRULL, ARC_TRAIL, AWE_STRIKE, BOON_REFLECTION, CHAOSLACE, CLOAK_OF_MISTS,
    COLOSSAPEDE, DERMOPLASM, DIRGE_OF_DREAD, EXALTED_ANGEL, GATHER_SPECIMENS, GOBLIN_RAIDER,
    HOLLOWHENGE_BEAST, INESCAPABLE_BRUTE, ISLAND, LAUNCH, LIFELINK, LLANOWAR_ELVES, MIMIC_VAT,
    MOUNTAIN, MURAGANDA_PETROGLYPHS, PLAINS, PURELACE, REASSEMBLING_SKELETON, REDIRECT,
    RUNECLAW_BEAR, SILVERCHASE_FOX, STANDSTILL, SWAMP, SWIFT_MANEUVER, WALKING_CORPSE, WORSHIP,
};

const EMPTY_VAT: &[Scenario] =
    &[
        Scenario::new("Mimic Vat taps but makes no token before its first imprint")
            .battlefield(P0, &[MIMIC_VAT, ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.activates(MIMIC_VAT, 1),
                Resolve,
                ME.tapped(MIMIC_VAT, 1),
                ME.has_cards(Zone::Battlefield, 4),
            ]),
    ];

const SPELL_COLOR: &[Scenario] =
    &[
        Scenario::new("Purelace turns a black creature spell white through resolution")
            .interaction(&[WALKING_CORPSE])
            .battlefield(P0, &[SWAMP, SWAMP, PLAINS])
            .hand(P0, &[WALKING_CORPSE, PURELACE])
            .actions(&[
                ME.casts(WALKING_CORPSE),
                ME.casts(PURELACE),
                ME.targets(WALKING_CORPSE),
                Resolve,
                Resolve,
                ME.colored(Zone::Battlefield, WALKING_CORPSE, Colors::WHITE),
            ]),
    ];

const ABILITIES: &[Scenario] = &[
    Scenario::new("Goblin Raider's own blocking restriction keeps it from getting the bonus")
        .interaction(&[GOBLIN_RAIDER, RUNECLAW_BEAR])
        .battlefield(P0, &[MURAGANDA_PETROGLYPHS, GOBLIN_RAIDER, RUNECLAW_BEAR])
        .actions(&[ME.pt(GOBLIN_RAIDER, 2, 2), ME.pt(RUNECLAW_BEAR, 4, 4)]),
    Scenario::new(
        "Runeclaw Bear keeps the bonus through color and blocking changes until it gains flying",
    )
    .interaction(&[RUNECLAW_BEAR, CHAOSLACE, CLOAK_OF_MISTS, LAUNCH])
    .battlefield(
        P0,
        &[
            MURAGANDA_PETROGLYPHS,
            RUNECLAW_BEAR,
            MOUNTAIN,
            ISLAND,
            ISLAND,
            ISLAND,
            ISLAND,
        ],
    )
    .hand(P0, &[CHAOSLACE, CLOAK_OF_MISTS, LAUNCH])
    .actions(&[
        ME.casts(CHAOSLACE),
        ME.targets(RUNECLAW_BEAR),
        Resolve,
        ME.colored(Zone::Battlefield, RUNECLAW_BEAR, Colors::RED),
        ME.pt(RUNECLAW_BEAR, 4, 4),
        ME.casts(CLOAK_OF_MISTS),
        Resolve,
        ME.pt(RUNECLAW_BEAR, 4, 4),
        ME.casts(LAUNCH),
        Resolve,
        ME.pt(RUNECLAW_BEAR, 2, 2),
    ]),
];

const ENTERS: &[Scenario] =
    &[
        Scenario::new("Absolver Thrull destroys an enchantment as its enters trigger resolves")
            .interaction(&[MURAGANDA_PETROGLYPHS])
            .battlefield(P0, &[PLAINS; 4])
            .battlefield(P1, &[MURAGANDA_PETROGLYPHS])
            .hand(P0, &[ABSOLVER_THRULL])
            .actions(&[
                ME.casts(ABSOLVER_THRULL),
                Resolve,
                ME.controls(ABSOLVER_THRULL, 1),
                stack(1),
                Resolve,
                THEM.has(Zone::Graveyard, MURAGANDA_PETROGLYPHS, 1),
            ]),
    ];

const RETURN: &[Scenario] =
    &[
        Scenario::new("Reassembling Skeleton stops offering its return once it enters tapped")
            .battlefield(P0, &[SWAMP; 4])
            .graveyard(P0, &[REASSEMBLING_SKELETON])
            .actions(&[
                ME.activates(REASSEMBLING_SKELETON, 0),
                Resolve,
                ME.tapped(REASSEMBLING_SKELETON, 1),
                ME.can_activate(REASSEMBLING_SKELETON, false),
            ]),
    ];

const CYCLING: &[Scenario] =
    &[
        Scenario::new("Only cycling Dirge of Dread asks which creature gains fear")
            .interaction(&[RUNECLAW_BEAR, LLANOWAR_ELVES])
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, RUNECLAW_BEAR])
            .battlefield(P1, &[LLANOWAR_ELVES])
            .hand(P0, &[DIRGE_OF_DREAD, DIRGE_OF_DREAD])
            .actions(&[
                ME.casts(DIRGE_OF_DREAD),
                Resolve,
                ME.activates(DIRGE_OF_DREAD, 1),
                ME.targets(RUNECLAW_BEAR),
                stack(2),
                Resolve,
                ME.yes(),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];

const SACRIFICE: &[Scenario] = &[Scenario::new(
    "Exiling Standstill before its controller can sacrifice it leaves both hands empty",
)
.interaction(&[SILVERCHASE_FOX, LLANOWAR_ELVES])
.battlefield(
    P0,
    &[
        STANDSTILL,
        SILVERCHASE_FOX,
        PLAINS,
        PLAINS,
        crate::names::FOREST,
    ],
)
.library(P1, &[ISLAND; 4])
.hand(P0, &[LLANOWAR_ELVES])
.actions(&[
    ME.casts(LLANOWAR_ELVES),
    stack(2),
    ME.activates(SILVERCHASE_FOX, 0),
    Resolve,
    ME.has(Zone::Exile, STANDSTILL, 1),
    Resolve,
    THEM.has_cards(Zone::Hand, 0),
    ME.has_cards(Zone::Hand, 0),
    Resolve,
    ME.controls(LLANOWAR_ELVES, 1),
])];

const REPLACED_COST: &[Scenario] =
    &[
        Scenario::new("Dermoplasm returns to hand even though the opponent gets Exalted Angel")
            .interaction(&[EXALTED_ANGEL, GATHER_SPECIMENS])
            .battlefield(P0, &[ISLAND; 7])
            .hand(P0, &[DERMOPLASM, EXALTED_ANGEL])
            .battlefield(P1, &[ISLAND; 6])
            .hand(P1, &[GATHER_SPECIMENS])
            .actions(&[
                ME.casts_face(DERMOPLASM, FaceIx::DOWN),
                Resolve,
                ME.passes(),
                THEM.casts(GATHER_SPECIMENS),
                Resolve,
                Action::TurnFaceUp {
                    player: P0,
                    card: DERMOPLASM,
                },
                ME.picks_up_to(EXALTED_ANGEL),
                THEM.controls(EXALTED_ANGEL, 1),
                ME.has(Zone::Hand, DERMOPLASM, 1),
            ]),
    ];

const PREVENT_TWO: &[Scenario] =
    &[
        Scenario::new("Boon Reflection doubles only the lifelink from unprevented wither damage")
            .interaction(&[INESCAPABLE_BRUTE, LIFELINK, RUNECLAW_BEAR, SWIFT_MANEUVER])
            .battlefield(P0, &[BOON_REFLECTION, INESCAPABLE_BRUTE, PLAINS])
            .hand(P0, &[LIFELINK])
            .battlefield(P1, &[RUNECLAW_BEAR, PLAINS, PLAINS])
            .hand(P1, &[SWIFT_MANEUVER])
            .actions(&[
                ME.casts(LIFELINK),
                ME.targets(INESCAPABLE_BRUTE),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(INESCAPABLE_BRUTE),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.passes(),
                THEM.casts(SWIFT_MANEUVER),
                THEM.targets(RUNECLAW_BEAR),
                advance_to(1, TurnStep::CombatDamage),
                THEM.counters(RUNECLAW_BEAR, CounterKind::MinusOne, 1),
                THEM.pt(RUNECLAW_BEAR, 1, 1),
                ME.controls(INESCAPABLE_BRUTE, 1),
                ME.life(22),
            ]),
    ];

const SIMULTANEOUS: &[Scenario] = &[Scenario::new(
    "Worship sees the life gained from Awe Strike alongside the other attacker's damage",
)
.interaction(&[WORSHIP, GOBLIN_RAIDER, COLOSSAPEDE, HOLLOWHENGE_BEAST])
.battlefield(P0, &[COLOSSAPEDE, HOLLOWHENGE_BEAST])
.battlefield(P1, &[WORSHIP, GOBLIN_RAIDER, PLAINS])
.life(P1, 2)
.hand(P1, &[AWE_STRIKE])
.actions(&[
    advance_to(1, TurnStep::BeginningOfCombat),
    ME.passes(),
    THEM.passes(),
    ME.attacks_with(COLOSSAPEDE),
    ME.attacks_with(HOLLOWHENGE_BEAST),
    advance_to(1, TurnStep::DeclareBlockers),
    ME.passes(),
    THEM.casts(AWE_STRIKE),
    THEM.targets(COLOSSAPEDE),
    advance_to(1, TurnStep::CombatDamage),
    THEM.life(2),
])];

const SWAP: &[Scenario] = &[
    Scenario::new("Redirect swaps the two damage amounts on Arc Trail")
        .interaction(&[ARC_TRAIL, RUNECLAW_BEAR, LLANOWAR_ELVES])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, ISLAND, ISLAND])
        .battlefield(P1, &[RUNECLAW_BEAR, LLANOWAR_ELVES])
        .hand(P0, &[ARC_TRAIL, REDIRECT])
        .actions(&[
            ME.casts(ARC_TRAIL),
            ME.targets(RUNECLAW_BEAR),
            ME.targets(LLANOWAR_ELVES),
            ME.casts(REDIRECT),
            Resolve,
            ME.targets(LLANOWAR_ELVES),
            ME.targets(RUNECLAW_BEAR),
            Resolve,
            THEM.has(Zone::Graveyard, LLANOWAR_ELVES, 1),
            THEM.controls(RUNECLAW_BEAR, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MIMIC_VAT, EMPTY_VAT),
    (PURELACE, SPELL_COLOR),
    (MURAGANDA_PETROGLYPHS, ABILITIES),
    (ABSOLVER_THRULL, ENTERS),
    (REASSEMBLING_SKELETON, RETURN),
    (DIRGE_OF_DREAD, CYCLING),
    (STANDSTILL, SACRIFICE),
    (DERMOPLASM, REPLACED_COST),
    (BOON_REFLECTION, PREVENT_TWO),
    (AWE_STRIKE, SIMULTANEOUS),
    (REDIRECT, SWAP),
];
