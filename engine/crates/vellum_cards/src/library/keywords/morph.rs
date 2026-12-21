//! Casting a spell face down and turning a permanent face up for morph.

use vellum_card::{Colors, FaceIx, Keywords, Subtypes, Types, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, PermanentState, Resolve, SnapshotRef, THEM, stack};

use crate::names;

const GUIDE: &str = names::ABZAN_GUIDE;
const FACE_DOWN: SnapshotRef = SnapshotRef {
    zone: Zone::Battlefield,
    player: P0,
    name: None,
    index: 0,
};
const TURN_UP: Action = Action::TurnFaceUp {
    player: P0,
    card: GUIDE,
};

pub const HIDDEN: &[Scenario] = &[Scenario::new(
    "Abzan Guide stays hidden until it leaves the battlefield for its owner's hand",
)
.interaction(&[names::CRUSH_OF_TENTACLES])
.hand(P0, &[GUIDE, names::CRUSH_OF_TENTACLES])
.battlefield(P0, &[names::ISLAND; 9])
.actions(&[
    ME.casts_face(GUIDE, FaceIx::DOWN),
    ME.tapped(names::ISLAND, 3),
    Resolve,
    ME.face_down(GUIDE, 1),
    Action::assert(Assertion::ManaValue {
        object: FACE_DOWN,
        value: 0,
    }),
    Action::assert(Assertion::PermanentState {
        object: FACE_DOWN,
        state: PermanentState {
            colors: Colors::NONE,
            types: Types::CREATURE,
            subtypes: Subtypes::NONE,
            all_creature_types: false,
            keywords: Keywords::NONE,
            damage: 0,
            attached_to: None,
            enchanted_player: None,
            pt: Some((2, 2)),
        },
    }),
    ME.casts(names::CRUSH_OF_TENTACLES),
    Resolve,
    ME.has(Zone::Hand, GUIDE, 1),
])];

pub const MORPH: &[Scenario] = &[
    Scenario::new("Chalice at zero counters a face-down Abzan Guide")
        .interaction(&[names::CHALICE_OF_THE_VOID])
        .hand(P0, &[GUIDE])
        .battlefield(P0, &[names::FOREST; 3])
        .battlefield(P1, &[names::CHALICE_OF_THE_VOID])
        .actions(&[
            ME.casts_face(GUIDE, FaceIx::DOWN),
            ME.tapped(names::FOREST, 3),
            stack(2),
            Resolve,
            ME.has(Zone::Graveyard, GUIDE, 1),
            stack(0),
        ]),
    Scenario::new("Giant Growth still targets Abzan Guide after it turns face up")
        .interaction(&[names::GIANT_GROWTH])
        .hand(P0, &[GUIDE, names::GIANT_GROWTH])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::SWAMP,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts_face(GUIDE, FaceIx::DOWN),
            Resolve,
            ME.casts(names::GIANT_GROWTH),
            TURN_UP,
            ME.pt(GUIDE, 4, 4),
            stack(1),
            Resolve,
            ME.pt(GUIDE, 7, 7),
        ]),
    Scenario::new("Soul Warden gains life when Abzan Guide enters but not when it turns face up")
        .interaction(&[names::SOUL_WARDEN])
        .hand(P0, &[GUIDE])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::SWAMP,
                names::PLAINS,
            ],
        )
        .battlefield(P1, &[names::SOUL_WARDEN])
        .actions(&[
            ME.casts_face(GUIDE, FaceIx::DOWN),
            Resolve,
            Resolve,
            THEM.life(21),
            TURN_UP,
            ME.pt(GUIDE, 4, 4),
            ME.tapped(names::FOREST, 6),
            ME.tapped(names::SWAMP, 1),
            ME.tapped(names::PLAINS, 1),
            stack(0),
            THEM.life(21),
        ]),
    Scenario::new("The second morph turns face up while the earlier one stays face down")
        .interaction(&[names::WOOLLY_LOXODON])
        .hand(P0, &[names::WOOLLY_LOXODON, GUIDE])
        .battlefield(
            P0,
            &[
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::SWAMP,
                names::PLAINS,
            ],
        )
        .actions(&[
            ME.casts_face(names::WOOLLY_LOXODON, FaceIx::DOWN),
            Resolve,
            ME.casts_face(GUIDE, FaceIx::DOWN),
            Resolve,
            ME.face_down(GUIDE, 1),
            ME.face_down(names::WOOLLY_LOXODON, 1),
            TURN_UP,
            ME.pt(GUIDE, 4, 4),
            ME.face_down(names::WOOLLY_LOXODON, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(GUIDE, HIDDEN), (GUIDE, MORPH)];
