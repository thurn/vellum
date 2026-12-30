//! Face-down permanents that an effect lists other characteristics for, as "They're 2/2 Cyberman
//! artifact creatures" and "They're 2/2 Horror creatures" do. A permanent is turned face down where it is, and cards are put onto
//! the battlefield face down from a library, from graveyards and from exile. None of them is
//! manifested, so only a card with morph or disguise can be turned face up (see [CR 708.2a]).
//!
//! [CR 708.2a]: https://yawgatog.com/resources/magic-rules/#R7082a

use vellum_card::{Colors, CounterKind, FaceIx, Subtype, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const CONVERSION: &str = names::CYBER_CONVERSION;
const CYBERSHIP: &str = names::CYBERSHIP;
const HARVESTER: &str = names::ILLITHID_HARVESTER;
const HEAVEN: &str = names::DEATH_IN_HEAVEN;
const CONTROLLER: &str = names::THE_CYBER_CONTROLLER;
/// Creates two Soldier tokens.
const RAISE_THE_ALARM: &str = names::RAISE_THE_ALARM;
const SOLDIER: &str = "Soldier Token";
/// A transforming double-faced 1/1.
const DELVER: &str = names::DELVER_OF_SECRETS;
/// A 4/3 flier with disguise {4}{W}.
const PHANTOM: &str = names::DEFENESTRATED_PHANTOM;
/// "Put target face-up exiled card into its owner's graveyard."
const PULL: &str = names::PULL_FROM_ETERNITY;
const VANILLA: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// Cyber Conversion: "Turn target creature face down. It's a 2/2 Cyberman artifact creature."
pub const TURNED_IN_PLACE: &[Scenario] = &[
    Scenario::new("Cyber Conversion turns an opponent's creature into a colorless 2/2 Cyberman")
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[PHANTOM])
        .interaction(&[PHANTOM])
        .hand(P0, &[CONVERSION])
        .actions(&[
            ME.casts(CONVERSION),
            Resolve,
            THEM.face_down(PHANTOM, 1),
            THEM.pt(PHANTOM, 2, 2),
            THEM.has_subtype(PHANTOM, Subtype::Cyberman, true),
            THEM.colored(Zone::Battlefield, PHANTOM, Colors::NONE),
        ]),
    // CR 712.13: "Double-faced permanents can’t be turned face down."
    Scenario::new("Cyber Conversion does nothing to a double-faced creature")
        .interaction(&[DELVER])
        .battlefield(P0, &[ISLAND, ISLAND])
        .battlefield(P1, &[DELVER])
        .hand(P0, &[CONVERSION])
        .actions(&[
            ME.casts(CONVERSION),
            Resolve,
            THEM.face_down(DELVER, 0),
            THEM.pt(DELVER, 1, 1),
        ]),
    Scenario::new("Cyber Conversion turns a creature token face down")
        .interaction(&[RAISE_THE_ALARM])
        .battlefield(P0, &[ISLAND, ISLAND, PLAINS, PLAINS])
        .hand(P0, &[CONVERSION, RAISE_THE_ALARM])
        .actions(&[
            ME.casts(RAISE_THE_ALARM),
            Resolve,
            ME.casts(CONVERSION),
            Resolve,
            ME.controls(SOLDIER, 2),
            ME.face_down(SOLDIER, 1),
        ]),
    // Its card still has disguise, however it came to be face down.
    Scenario::new("A creature that Cyber Conversion turned down turns up for its disguise cost")
        .interaction(&[PHANTOM])
        .battlefield(
            P0,
            &[
                PHANTOM, ISLAND, ISLAND, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .hand(P0, &[CONVERSION])
        .actions(&[
            ME.casts(CONVERSION),
            Resolve,
            ME.pt(PHANTOM, 2, 2),
            Action::TurnFaceUp {
                player: P0,
                card: PHANTOM,
            },
            ME.face_down(PHANTOM, 0),
            ME.pt(PHANTOM, 4, 3),
            ME.has_subtype(PHANTOM, Subtype::Cyberman, false),
        ]),
];

/// Illithid Harvester: "When this creature enters, turn any number of target tapped nontoken creatures
/// face down. They're 2/2 Horror creatures."
pub const TURNED_INTO_HORRORS: &[Scenario] = &[
    Scenario::new("Illithid Harvester turns both players' tapped creatures into colorless Horrors")
        .battlefield(P0, &[ISLAND; 5])
        .permanents(
            P0,
            &[Permanent::new(BEARS)
                .tapped()
                .counters(CounterKind::PlusOne, 1)],
        )
        .permanents(P1, &[Permanent::new(VANILLA).tapped()])
        .hand(P0, &[HARVESTER])
        .actions(&[
            ME.casts(HARVESTER),
            Resolve,
            ME.target_count(2),
            // The other tapped creature is then the only one left to target.
            ME.targets(BEARS),
            Resolve,
            // It keeps its counter and stays tapped (see CR 708.2b): only its face changed.
            ME.face_down(BEARS, 1),
            ME.pt(BEARS, 3, 3),
            ME.tapped(BEARS, 1),
            ME.has_subtype(BEARS, Subtype::Horror, true),
            ME.has_subtype(BEARS, Subtype::Bear, false),
            ME.colored(Zone::Battlefield, BEARS, Colors::NONE),
            THEM.face_down(VANILLA, 1),
            THEM.pt(VANILLA, 2, 2),
            THEM.has_subtype(VANILLA, Subtype::Horror, true),
            ME.pt(HARVESTER, 4, 4),
        ]),
    // CR 712.13: "Double-faced permanents can’t be turned face down."
    Scenario::new("Illithid Harvester leaves a tapped double-faced creature face up")
        .interaction(&[DELVER])
        .battlefield(P0, &[ISLAND; 5])
        .permanents(P1, &[Permanent::new(DELVER).tapped()])
        .hand(P0, &[HARVESTER])
        .actions(&[
            ME.casts(HARVESTER),
            Resolve,
            ME.target_count(1),
            Resolve,
            THEM.face_down(DELVER, 0),
            THEM.pt(DELVER, 1, 1),
            THEM.has_subtype(DELVER, Subtype::Horror, false),
        ]),
    // CR 708.2b: "A face-down permanent can’t be turned face down."
    Scenario::new("Illithid Harvester leaves a creature that was face down already a plain 2/2")
        .battlefield(P0, &[ISLAND; 5])
        .permanents(P1, &[Permanent::new(VANILLA).manifested().tapped()])
        .hand(P0, &[HARVESTER])
        .actions(&[
            ME.casts(HARVESTER),
            Resolve,
            ME.target_count(1),
            Resolve,
            THEM.face_down(VANILLA, 1),
            THEM.has_subtype(VANILLA, Subtype::Horror, false),
        ]),
    Scenario::new("A creature that Illithid Harvester turned down is no Horror once it turns up")
        .interaction(&[PHANTOM])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .permanents(P0, &[Permanent::new(PHANTOM).tapped()])
        .hand(P0, &[HARVESTER])
        .actions(&[
            ME.casts(HARVESTER),
            Resolve,
            ME.target_count(1),
            Resolve,
            ME.has_subtype(PHANTOM, Subtype::Horror, true),
            Action::TurnFaceUp {
                player: P0,
                card: PHANTOM,
            },
            ME.face_down(PHANTOM, 0),
            ME.pt(PHANTOM, 4, 3),
            ME.has_subtype(PHANTOM, Subtype::Horror, false),
        ]),
    Scenario::new("Plant Tadpoles taps the creatures that Illithid Harvester then turns face down")
        .battlefield(P0, &[ISLAND; 9])
        .battlefield(P1, &[VANILLA, BEARS])
        .hand(P0, &[HARVESTER])
        .actions(&[
            ME.casts_face(HARVESTER, FaceIx::BACK),
            ME.x(2),
            ME.targets(VANILLA),
            Resolve,
            THEM.tapped(VANILLA, 1),
            THEM.tapped(BEARS, 1),
            ME.has(Zone::Exile, HARVESTER, 1),
            ME.casts(HARVESTER),
            Resolve,
            ME.target_count(2),
            ME.targets(VANILLA),
            Resolve,
            THEM.face_down(VANILLA, 1),
            THEM.face_down(BEARS, 1),
            THEM.tapped(BEARS, 1),
        ]),
];

/// Cybership: two cards of any type from the damaged player's library.
pub const FROM_A_LIBRARY: &[Scenario] = &[Scenario::new(
    "Cybership puts a creature card and a land card from the damaged player's library down",
)
.battlefield(P0, &[CYBERSHIP, BEARS, BEARS])
.library(P1, &[VANILLA, ISLAND, BEARS])
.actions(&[
    ME.activates(CYBERSHIP, 1),
    Resolve,
    ME.passes(),
    ME.attacks_with(CYBERSHIP),
    advance_to(1, TurnStep::CombatDamage),
    Resolve,
    THEM.life(12),
    ME.face_down(VANILLA, 1),
    ME.face_down(ISLAND, 1),
    ME.pt(ISLAND, 2, 2),
    ME.has_subtype(ISLAND, Subtype::Cyberman, true),
    THEM.controls(VANILLA, 0),
    THEM.library_top(&[BEARS]),
])];

/// The Cyber-Controller: X is the spell's, and only creature cards that were milled are put onto
/// the battlefield, from each opponent's graveyard.
pub const MILLED: &[Scenario] = &[
    Scenario::new("The Cyber-Controller takes the milled creature card and no older one")
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, ISLAND, ISLAND])
        .graveyard(P1, &[BEARS])
        .library(P1, &[VANILLA, ISLAND, SWAMP])
        .hand(P0, &[CONTROLLER])
        .actions(&[
            ME.casts(CONTROLLER),
            ME.x(2),
            Resolve,
            stack(1),
            Resolve,
            ME.face_down(VANILLA, 1),
            ME.pt(VANILLA, 3, 3),
            ME.pt(CONTROLLER, 3, 3),
            THEM.has(Zone::Graveyard, ISLAND, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.library_top(&[SWAMP]),
        ]),
    Scenario::new("The Cyber-Controller mills each of two opponents and controls both creatures")
        .seats(3)
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, ISLAND])
        .library(P1, &[VANILLA, ISLAND])
        .library(P2, &[BEARS, ISLAND])
        .hand(P0, &[CONTROLLER])
        .actions(&[
            ME.casts(CONTROLLER),
            ME.x(1),
            Resolve,
            stack(1),
            Resolve,
            ME.face_down(VANILLA, 1),
            ME.face_down(BEARS, 1),
            ME.pt(VANILLA, 3, 3),
            ME.pt(BEARS, 3, 3),
        ]),
];

/// Death in Heaven: chapter III finds the creature cards its first two chapters exiled.
pub const EXILED_WITH_IT: &[Scenario] = &[
    Scenario::new(
        "Death in Heaven puts the creature cards from both graveyards down on chapter III",
    )
    .battlefield(P0, &[SWAMP; 4])
    .graveyard(P0, &[BEARS])
    .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
    .library(P1, &[VANILLA, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
    .hand(P0, &[HEAVEN])
    .actions(&[
        ME.casts(HEAVEN),
        Resolve,
        ME.targets_player(THEM),
        Resolve,
        THEM.has(Zone::Exile, VANILLA, 1),
        THEM.has(Zone::Exile, ISLAND, 1),
        advance_to(3, TurnStep::Draw),
        ME.passes(),
        ME.targets_player(ME),
        Resolve,
        ME.has(Zone::Exile, BEARS, 1),
        advance_to(5, TurnStep::PrecombatMain),
        Resolve,
        ME.face_down(VANILLA, 1),
        ME.face_down(BEARS, 1),
        ME.has_subtype(VANILLA, Subtype::Cyberman, true),
        THEM.has(Zone::Exile, ISLAND, 1),
        ME.has(Zone::Graveyard, HEAVEN, 1),
    ]),
    // CR 607.2a: "The second ability refers only to cards in the exile zone that were put there as
    // a result of an instruction to exile them in the first ability." A card that left exile is
    // another object (see CR 400.7), wherever it goes next.
    Scenario::new("Death in Heaven leaves a creature card that has left exile in the graveyard")
        .interaction(&[PULL])
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, PLAINS, PLAINS])
        .graveyard(P1, &[VANILLA, BEARS])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[HEAVEN, PULL])
        .actions(&[
            ME.casts(HEAVEN),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.has(Zone::Exile, VANILLA, 1),
            advance_to(3, TurnStep::Draw),
            ME.casts(PULL),
            ME.targets(VANILLA),
            Resolve,
            THEM.has(Zone::Graveyard, VANILLA, 1),
            ME.passes(),
            ME.targets_player(ME),
            Resolve,
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            ME.face_down(BEARS, 1),
            ME.controls(VANILLA, 0),
            THEM.has(Zone::Graveyard, VANILLA, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CONVERSION, TURNED_IN_PLACE),
    (HARVESTER, TURNED_INTO_HORRORS),
    (CYBERSHIP, FROM_A_LIBRARY),
    (CONTROLLER, MILLED),
    (HEAVEN, EXILED_WITH_IT),
];
