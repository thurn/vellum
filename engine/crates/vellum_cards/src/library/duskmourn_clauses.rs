//! Clauses of Duskmourn's cards that needed their own support: a copy exception that adds a
//! color ([CR 707.9b]), "if this is tapped" asked of a source that has left ([CR 608.2h]), a
//! shuffle into the library of a card's own owner, a search of hand, graveyard and library,
//! a copy exception on a half of a Room, and "whenever you turn a permanent face up".
//!
//! [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_card::FaceIx;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const VANILLA: &str = props::VANILLA.card;

const ADDED_COLOR: &[Scenario] =
    &[
        Scenario::new("The Jolly Balloon Man's copy is red as well as blue")
            .interaction(&[names::BLUE_ELEMENTAL_BLAST])
            .battlefield(
                P0,
                &[names::THE_JOLLY_BALLOON_MAN, VANILLA, names::MOUNTAIN],
            )
            .battlefield(P1, &[names::ISLAND])
            .hand(P1, &[names::BLUE_ELEMENTAL_BLAST])
            .actions(&[
                ME.activates(names::THE_JOLLY_BALLOON_MAN, 0),
                Resolve,
                ME.controls(VANILLA, 2),
                ME.passes(),
                THEM.casts(names::BLUE_ELEMENTAL_BLAST),
                THEM.targets(VANILLA),
                ME.controls(VANILLA, 1),
            ]),
    ];

/// Nim Abomination's "if this creature is untapped" after it has died: it was untapped as it
/// last existed, so its controller still loses 3 life, and not if it was tapped by then.
const TAPPED_AS_IT_LEFT: &[Scenario] = &[
    Scenario::new("Nim Abomination that left untapped still costs 3 life")
        .interaction(&[names::MURDER])
        .battlefield(P0, &[names::NIM_ABOMINATION])
        .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P1, &[names::MURDER])
        .actions(&[
            // The opponent holds Murder, so they get priority before attacks.
            THEM.passes(),
            THEM.passes(),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(1, TurnStep::End),
            ME.passes(),
            // Neither player can respond to Murder, so it resolves as it is cast.
            THEM.casts(names::MURDER),
            ME.controls(names::NIM_ABOMINATION, 0),
            Resolve,
            ME.life(17),
        ]),
    Scenario::new("Nim Abomination that left tapped costs no life")
        .interaction(&[names::MURDER, names::BLINDING_MAGE])
        .battlefield(P0, &[names::NIM_ABOMINATION])
        .battlefield(
            P1,
            &[
                names::BLINDING_MAGE,
                names::PLAINS,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P1, &[names::MURDER])
        .actions(&[
            // The opponent holds Murder, so they get priority before attacks.
            THEM.passes(),
            THEM.passes(),
            ME.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(1, TurnStep::End),
            ME.passes(),
            THEM.activates(names::BLINDING_MAGE, 0),
            THEM.targets(names::NIM_ABOMINATION),
            Resolve,
            ME.passes(),
            // Both creatures are legal targets. Neither player can then respond, so Murder
            // resolves at once.
            THEM.casts(names::MURDER),
            THEM.targets(names::NIM_ABOMINATION),
            ME.controls(names::NIM_ABOMINATION, 0),
            Resolve,
            ME.life(20),
        ]),
];

const SHUFFLES_ITS_HOST: &[Scenario] = &[Scenario::new(
    "Stay Hidden, Stay Silent shuffles the creature it enchanted into its owner's library",
)
.battlefield(P0, &[names::ISLAND; 8])
.battlefield(P1, &[VANILLA])
.hand(P0, &[names::STAY_HIDDEN_STAY_SILENT])
.library(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
.actions(&[
    ME.casts(names::STAY_HIDDEN_STAY_SILENT),
    Resolve,
    Resolve,
    ME.activates(names::STAY_HIDDEN_STAY_SILENT, 3),
    Resolve,
    THEM.has(Zone::Library, VANILLA, 1),
])];

const HAND_SEARCH: &[Scenario] = &[Scenario::new("Say Its Name finds Altanak in the hand")
    .interaction(&[names::ALTANAK_THE_THRICE_CALLED])
    .graveyard(
        P0,
        &[
            names::SAY_ITS_NAME,
            names::SAY_ITS_NAME,
            names::SAY_ITS_NAME,
        ],
    )
    .hand(P0, &[names::ALTANAK_THE_THRICE_CALLED])
    .actions(&[
        ME.activates(names::SAY_ITS_NAME, 1),
        Resolve,
        ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
        ME.picks_up_to(names::ALTANAK_THE_THRICE_CALLED),
        ME.controls(names::ALTANAK_THE_THRICE_CALLED, 1),
    ])];

const ROOM: &str = names::MIRROR_ROOM_FRACTURED_REALM;

/// Both doors unlocked, Mirror Room's trigger is Fractured Realm's to double, and its copy
/// still has the exception that Mirror Room's half lists.
const ROOM_HALF_EXCEPTION: &[Scenario] =
    &[
        Scenario::new("Mirror Room unlocked beside Fractured Realm copies the creature twice")
            .battlefield(P0, &[names::ISLAND; 12])
            .hand(P0, &[ROOM, VANILLA])
            .actions(&[
                ME.casts(VANILLA),
                Resolve,
                ME.casts_face(ROOM, FaceIx::BACK),
                Resolve,
                ME.unlocks(ROOM, names::MIRROR_ROOM),
                stack(2),
                Resolve,
                Resolve,
                ME.controls(VANILLA, 3),
            ]),
    ];

/// Each player has a Growing Dread, and only the one whose controller turns the card face up
/// triggers.
const TURNED_BY_YOU: &[Scenario] = &[
    Scenario::new("Growing Dread counts a card you turn face up")
        .battlefield(
            P0,
            &[names::FOREST, names::ISLAND, names::ISLAND, names::ISLAND],
        )
        .battlefield(P1, &[names::GROWING_DREAD])
        .hand(P0, &[names::GROWING_DREAD])
        .library(P0, &[VANILLA, names::ISLAND])
        .actions(&[
            ME.casts(names::GROWING_DREAD),
            Resolve,
            Resolve,
            ME.picks(VANILLA),
            Action::TurnFaceUp {
                player: P0,
                card: VANILLA,
            },
            Resolve,
            ME.counters(VANILLA, CounterKind::PlusOne, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::THE_JOLLY_BALLOON_MAN, ADDED_COLOR),
    (names::NIM_ABOMINATION, TAPPED_AS_IT_LEFT),
    (names::STAY_HIDDEN_STAY_SILENT, SHUFFLES_ITS_HOST),
    (names::SAY_ITS_NAME, HAND_SEARCH),
    (names::MIRROR_ROOM_FRACTURED_REALM, ROOM_HALF_EXCEPTION),
    (names::GROWING_DREAD, TURNED_BY_YOU),
];
