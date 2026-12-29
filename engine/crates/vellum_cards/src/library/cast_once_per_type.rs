//! Tracked exiled cards and limited permission to cast them: one free spell per nonland card type
//! ([`vellum_card::Governed::CastOncePerType`]), top-of-library casting with an additional
//! sacrifice cost ([`vellum_card::Governed::CastFromLibraryTopWithParts`]), indefinite face-down
//! exile permanent casting, face-up exile cost preserving identity, and double hideaway.

use vellum_engine::DecisionKind;
use vellum_engine::TurnStep;
use vellum_engine::Zone;
use vellum_engine::card::{Castings, FaceIx};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Pick, Resolve, THEM, advance_to};

use crate::names;

const AUGURY: &str = names::AMINATOUS_AUGURY;
const INTO_THE_PIT: &str = names::INTO_THE_PIT;
const MIND_FLAYER: &str = names::MIND_FLAYER_THE_SHADOW;
const PRIMORDIAL_MIST: &str = names::PRIMORDIAL_MIST;
const URSINE: &str = names::EVERCOAT_URSINE;

const ORNITHOPTER: &str = names::ORNITHOPTER;
const GOLD_MYR: &str = names::GOLD_MYR;
const BEARS: &str = names::GRIZZLY_BEARS;
const DISENCHANT: &str = names::DISENCHANT;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const FOREST: &str = names::FOREST;

const FREE_CAST_ORNITHOPTER: Action = Action::Cast {
    player: P0,
    card: ORNITHOPTER,
    face: FaceIx::FRONT,
    costs: Castings::FREE,
};

const FREE_CAST_GOLD_MYR: Action = Action::Cast {
    player: P0,
    card: GOLD_MYR,
    face: FaceIx::FRONT,
    costs: Castings::FREE,
};

const FREE_CAST_BEARS: Action = Action::Cast {
    player: P0,
    card: BEARS,
    face: FaceIx::FRONT,
    costs: Castings::FREE,
};

/// Aminatou's Augury puts a land onto the battlefield and lets its caster cast two artifact
/// creatures (one as an artifact, one as a creature) without paying their mana costs.
const AUGURY_SCENARIOS: &[Scenario] = &[
    Scenario::new("Aminatou's Augury puts a land and casts two artifact creatures for free")
        .interaction(&[GOLD_MYR])
        .hand(P0, &[AUGURY])
        .battlefield(P0, &[ISLAND; 8])
        .library(
            P0,
            &[
                PLAINS,
                ORNITHOPTER,
                GOLD_MYR,
                BEARS,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .actions(&[
            ME.casts(AUGURY),
            Resolve,
            ME.answers(DecisionKind::YesNo, Pick::Yes),
            ME.chooses(DecisionKind::ChooseObject, PLAINS),
            ME.has(Zone::Battlefield, PLAINS, 1),
            FREE_CAST_ORNITHOPTER,
            ME.answers(DecisionKind::ChooseObject, Pick::Named { name: "Artifact" }),
            Resolve,
            ME.has(Zone::Battlefield, ORNITHOPTER, 1),
            // Artifact is used, so Gold Myr is automatically cast as the Creature type.
            FREE_CAST_GOLD_MYR,
            Resolve,
            ME.has(Zone::Battlefield, GOLD_MYR, 1),
            // Both Artifact and Creature are now used, so Grizzly Bears cannot be cast.
            ME.has(Zone::Exile, BEARS, 1),
        ]),
    Scenario::new("A second Aminatou's Augury tracks its own exile group and unused types")
        .hand(P0, &[AUGURY, AUGURY])
        .battlefield(P0, &[ISLAND; 16])
        .library(
            P0,
            &[
                ORNITHOPTER,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                BEARS,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .actions(&[
            ME.casts(AUGURY),
            Resolve,
            ME.answers(DecisionKind::YesNo, Pick::No),
            FREE_CAST_ORNITHOPTER,
            ME.answers(DecisionKind::ChooseObject, Pick::Named { name: "Creature" }),
            Resolve,
            ME.has(Zone::Battlefield, ORNITHOPTER, 1),
            ME.casts(AUGURY),
            Resolve,
            ME.answers(DecisionKind::YesNo, Pick::No),
            // Second Augury has its own unused Creature slot.
            FREE_CAST_BEARS,
            Resolve,
            ME.has(Zone::Battlefield, BEARS, 1),
        ]),
];

/// Into the Pit lets its controller cast a spell from the top of their library by sacrificing a
/// nonland permanent, and stops once Into the Pit itself is sacrificed.
const INTO_THE_PIT_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Into the Pit casts the top spell by sacrificing a nonland permanent")
            .battlefield(P0, &[INTO_THE_PIT, ORNITHOPTER, FOREST, FOREST])
            .library(P0, &[BEARS, ISLAND])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: BEARS,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE.with_added_way(0),
                },
                ME.chooses(DecisionKind::ChooseObject, ORNITHOPTER),
                Resolve,
                ME.has(Zone::Battlefield, BEARS, 1),
                ME.has(Zone::Graveyard, ORNITHOPTER, 1),
            ]),
    ];

/// Mind Flayer, the Shadow exiles the bottom card of each opponent's library face down and keeps
/// casting permission and any-color spending after Mind Flayer leaves the battlefield.
const MIND_FLAYER_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Mind Flayer's exiled permanent stays castable with any color after departure",
)
.interaction(&[DISENCHANT])
.battlefield(P0, &[MIND_FLAYER, SWAMP, SWAMP])
.hand(P1, &[DISENCHANT])
.battlefield(P1, &[PLAINS, PLAINS])
.library(P1, &[ISLAND, BEARS])
.actions(&[
    advance_to(1, TurnStep::End),
    Resolve,
    ME.passes(),
    THEM.casts(DISENCHANT),
    ME.has(Zone::Graveyard, MIND_FLAYER, 1),
    advance_to(3, TurnStep::PrecombatMain),
    ME.casts(BEARS),
    Resolve,
    ME.controls(BEARS, 1),
])];

/// Primordial Mist manifests the top card and lets its controller exile that face-down permanent
/// face up to play it as a land this turn.
const PRIMORDIAL_MIST_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Primordial Mist exiles a manifested land face up and plays it this turn")
            .battlefield(P0, &[PRIMORDIAL_MIST])
            .library(P0, &[PLAINS, ISLAND])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.answers(DecisionKind::YesNo, Pick::Yes),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(PRIMORDIAL_MIST, 1),
                Resolve,
                ME.plays(PLAINS),
                ME.has(Zone::Battlefield, PLAINS, 1),
            ]),
    ];

/// Evercoat Ursine keeps both hideaway choices and lets its controller play one linked card per
/// combat damage hit.
const URSINE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Evercoat Ursine hides two cards and plays one on combat damage")
            .hand(P0, &[URSINE])
            .battlefield(P0, &[FOREST; 5])
            .library(P0, &[BEARS, ISLAND, ISLAND, ORNITHOPTER, ISLAND, ISLAND])
            .actions(&[
                ME.casts(URSINE),
                Resolve,
                // Two Hideaway 3 triggers fire together; order and resolve both.
                Action::order_trigger(P0, URSINE, 0),
                Resolve,
                ME.chooses(DecisionKind::ChooseObject, BEARS),
                Resolve,
                ME.chooses(DecisionKind::ChooseObject, ORNITHOPTER),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(URSINE),
                ME.chooses(DecisionKind::CastOffer, BEARS),
                Resolve,
                ME.has(Zone::Battlefield, BEARS, 1),
                ME.has(Zone::Exile, ORNITHOPTER, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AUGURY, AUGURY_SCENARIOS),
    (INTO_THE_PIT, INTO_THE_PIT_SCENARIOS),
    (MIND_FLAYER, MIND_FLAYER_SCENARIOS),
    (PRIMORDIAL_MIST, PRIMORDIAL_MIST_SCENARIOS),
    (URSINE, URSINE_SCENARIOS),
];
