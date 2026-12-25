//! What a permanent with disguise does as it is turned face up, and what turning it up costs: any
//! permanent card may have disguise
//! ([CR 702.168c](https://yawgatog.com/resources/magic-rules/#R702168c)), an ability is applied as
//! its permanent is turned up ([CR 708.11](https://yawgatog.com/resources/magic-rules/#R70811)),
//! the cost may have an {X}
//! ([CR 107.3d](https://yawgatog.com/resources/magic-rules/#R1073d)), and it may be reduced
//! ([CR 118.7a](https://yawgatog.com/resources/magic-rules/#R1187a)).

use vellum_card::{Colors, CounterKind, DecisionKind, FaceIx, ManaColor, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BRANCH: &str = names::BRANCH_OF_VITU_GHAZI;
const WEAPON: &str = names::CONCEALED_WEAPON;
const SMUGGLER: &str = names::BUBBLE_SMUGGLER;
const WARDEN: &str = names::CROWD_CONTROL_WARDEN;
const VINDICATOR: &str = names::AURELIAS_VINDICATOR;
const CODEBREAKER: &str = names::FUGITIVE_CODEBREAKER;
const MURDER: &str = names::MURDER;
const SHRIEKER: &str = names::HAUNTWOODS_SHRIEKER;
const SCALES: &str = names::HARDENED_SCALES;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const VANILLA: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const INSTANT: &str = props::INSTANT.card;
const SORCERY: &str = props::SORCERY.card;

/// Player 0 turns `card` face up.
const fn turn_up(card: &'static str) -> Action {
    Action::TurnFaceUp { player: P0, card }
}

/// A land with disguise, whose ability adds mana that lasts the turn.
pub const LAND: &[Scenario] = &[
    // Turning the land up is no land play, so the land played first doesn't stop it.
    Scenario::new(
        "Branch of Vitu-Ghazi is turned up after a land drop and its mana lasts the turn",
    )
    .battlefield(P0, &[ISLAND; 5])
    .hand(P0, &[BRANCH, ISLAND])
    .actions(&[
        ME.plays(ISLAND),
        ME.casts_face(BRANCH, FaceIx::DOWN_WARD),
        Resolve,
        ME.pt(BRANCH, 2, 2),
        turn_up(BRANCH),
        Resolve,
        ME.chooses_color(Colors::RED),
        ME.creature(BRANCH, false),
        ME.tapped(ISLAND, 6),
        ME.mana(ManaColor::Red, 2),
        advance_to(1, TurnStep::End),
        ME.mana(ManaColor::Red, 2),
        advance_to(2, TurnStep::Upkeep),
        ME.mana(ManaColor::Red, 0),
    ]),
    // It "is removed from combat" as it stops being a creature (CR 506.4).
    Scenario::new("An attacking Branch of Vitu-Ghazi turned face up deals no combat damage")
        .permanents(P0, &[Permanent::new(BRANCH).face_down()])
        .battlefield(P0, &[ISLAND; 3])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BRANCH),
            ME.attacking(BRANCH, 1),
            turn_up(BRANCH),
            ME.chooses_color(Colors::GREEN),
            ME.attacking(BRANCH, 0),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            ME.mana(ManaColor::Green, 2),
        ]),
];

/// An Equipment with disguise.
pub const EQUIPMENT: &[Scenario] = &[
    Scenario::new("Concealed Weapon attaches itself to a creature as it is turned face up")
        .battlefield(P0, &[MOUNTAIN; 6])
        .permanents(P0, &[Permanent::new(VANILLA)])
        .hand(P0, &[WEAPON])
        .actions(&[
            ME.casts_face(WEAPON, FaceIx::DOWN_WARD),
            Resolve,
            turn_up(WEAPON),
            Resolve,
            ME.creature(WEAPON, false),
            ME.pt(VANILLA, 5, 1),
            ME.tapped(MOUNTAIN, 6),
        ]),
    // The ruling: "You may turn Concealed Weapon face up even if you don't control any creatures."
    Scenario::new("Concealed Weapon is turned face up with no creature to attach to")
        .battlefield(P0, &[MOUNTAIN; 6])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[WEAPON])
        .actions(&[
            ME.casts_face(WEAPON, FaceIx::DOWN_WARD),
            Resolve,
            turn_up(WEAPON),
            stack(0),
            ME.face_down(WEAPON, 0),
            ME.controls(WEAPON, 1),
            ME.creature(WEAPON, false),
            THEM.pt(BEARS, 2, 2),
        ]),
];

/// "As this creature is turned face up, put four +1/+1 counters on it."
pub const FIXED: &[Scenario] = &[
    Scenario::new("Bubble Smuggler has its counters as it is turned face up, without the stack")
        .battlefield(P0, &[ISLAND; 9])
        .hand(P0, &[SMUGGLER])
        .actions(&[
            ME.casts_face(SMUGGLER, FaceIx::DOWN_WARD),
            Resolve,
            ME.pt(SMUGGLER, 2, 2),
            turn_up(SMUGGLER),
            stack(0),
            ME.counters(SMUGGLER, CounterKind::PlusOne, 4),
            ME.pt(SMUGGLER, 6, 5),
            ME.tapped(ISLAND, 9),
        ]),
    Scenario::new("Bubble Smuggler cast face up gets no counters")
        .battlefield(P0, &[ISLAND; 2])
        .hand(P0, &[SMUGGLER])
        .actions(&[
            ME.casts(SMUGGLER),
            Resolve,
            ME.counters(SMUGGLER, CounterKind::PlusOne, 0),
            ME.pt(SMUGGLER, 2, 1),
        ]),
    Scenario::new("Bubble Smuggler turned face up by an effect gets its counters too")
        .interaction(&[SHRIEKER])
        .battlefield(P0, &[SHRIEKER, ISLAND, ISLAND, ISLAND, FOREST, FOREST])
        .hand(P0, &[SMUGGLER])
        .actions(&[
            ME.casts_face(SMUGGLER, FaceIx::DOWN_WARD),
            Resolve,
            ME.activates(SHRIEKER, 1),
            Resolve,
            ME.yes(),
            ME.counters(SMUGGLER, CounterKind::PlusOne, 4),
        ]),
    Scenario::new("Hardened Scales adds a counter to those Bubble Smuggler is turned up with")
        .interaction(&[SCALES])
        .battlefield(P0, &[ISLAND; 9])
        .permanents(P0, &[Permanent::new(SCALES)])
        .hand(P0, &[SMUGGLER])
        .actions(&[
            ME.casts_face(SMUGGLER, FaceIx::DOWN_WARD),
            Resolve,
            turn_up(SMUGGLER),
            ME.counters(SMUGGLER, CounterKind::PlusOne, 5),
        ]),
];

/// "As this creature enters or is turned face up, put X +1/+1 counters on it, where X is the
/// number of other creatures you control."
pub const COUNTED: &[Scenario] = &[
    Scenario::new("Crowd-Control Warden counts its controller's other creatures as it turns up")
        .battlefield(P0, &[FOREST; 8])
        .permanents(P0, &[Permanent::new(VANILLA), Permanent::new(BEARS)])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[WARDEN])
        .actions(&[
            ME.casts_face(WARDEN, FaceIx::DOWN_WARD),
            Resolve,
            ME.counters(WARDEN, CounterKind::PlusOne, 0),
            turn_up(WARDEN),
            ME.counters(WARDEN, CounterKind::PlusOne, 2),
            ME.pt(WARDEN, 6, 6),
            ME.tapped(FOREST, 8),
        ]),
    Scenario::new("Crowd-Control Warden counts its controller's other creatures as it enters")
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST, PLAINS, VANILLA])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[WARDEN])
        .actions(&[
            ME.casts(WARDEN),
            Resolve,
            ME.counters(WARDEN, CounterKind::PlusOne, 1),
            ME.pt(WARDEN, 5, 5),
        ]),
];

/// "Disguise {X}{3}{W}", and up to X targets from the battlefield and graveyards.
pub const X_COST: &[Scenario] = &[
    Scenario::new("Aurelia's Vindicator exiles X creatures and creature cards and gives them back")
        .interaction(&[MURDER])
        .battlefield(P0, &[PLAINS; 9])
        .permanents(
            P0,
            &[
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .battlefield(P1, &[BEARS])
        .graveyard(P1, &[VANILLA, INSTANT])
        .hand(P0, &[VINDICATOR, MURDER])
        .actions(&[
            ME.casts_face(VINDICATOR, FaceIx::DOWN_WARD),
            Resolve,
            turn_up(VINDICATOR),
            ME.x(2),
            ME.target_count(2),
            // The second target is the one creature left.
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            THEM.has(Zone::Exile, VANILLA, 1),
            ME.casts(MURDER),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            THEM.has(Zone::Hand, VANILLA, 1),
        ]),
    Scenario::new("Aurelia's Vindicator gives one creature back to its owner's hand as it leaves")
        .interaction(&[MURDER])
        .battlefield(P0, &[PLAINS; 8])
        .permanents(
            P0,
            &[
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[VINDICATOR, MURDER])
        .actions(&[
            ME.casts_face(VINDICATOR, FaceIx::DOWN_WARD),
            Resolve,
            turn_up(VINDICATOR),
            ME.x(1),
            ME.target_count(1),
            Resolve,
            THEM.has(Zone::Exile, BEARS, 1),
            ME.casts(MURDER),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
        ]),
    Scenario::new("Aurelia's Vindicator exiles a creature card from its controller's graveyard")
        .battlefield(P0, &[PLAINS; 8])
        .battlefield(P1, &[BEARS])
        .graveyard(P0, &[VANILLA])
        .hand(P0, &[VINDICATOR])
        .actions(&[
            ME.casts_face(VINDICATOR, FaceIx::DOWN_WARD),
            Resolve,
            turn_up(VINDICATOR),
            ME.x(1),
            ME.target_count(1),
            ME.targets(VANILLA),
            Resolve,
            ME.has(Zone::Exile, VANILLA, 1),
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("The X of a disguise cost goes as high as the mana left")
        .battlefield(P0, &[PLAINS; 10])
        .hand(P0, &[VINDICATOR])
        .actions(&[
            ME.casts_face(VINDICATOR, FaceIx::DOWN_WARD),
            Resolve,
            turn_up(VINDICATOR),
            ME.deciding(DecisionKind::X, 4),
            ME.x(1),
            ME.tapped(PLAINS, 8),
        ]),
    Scenario::new("Aurelia's Vindicator with mana for no X is turned face up without asking")
        .battlefield(P0, &[PLAINS; 7])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[VINDICATOR])
        .actions(&[
            ME.casts_face(VINDICATOR, FaceIx::DOWN_WARD),
            Resolve,
            turn_up(VINDICATOR),
            Resolve,
            ME.pt(VINDICATOR, 4, 2),
            THEM.controls(BEARS, 1),
        ]),
    // The ruling: it "will become an illegal target even though it may be a creature card in a
    // graveyard when the ability resolves."
    Scenario::new("A creature that dies first is not exiled from the graveyard by the Vindicator")
        .interaction(&[MURDER])
        .battlefield(P0, &[PLAINS; 8])
        .permanents(
            P0,
            &[
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[VINDICATOR, MURDER])
        .actions(&[
            ME.casts_face(VINDICATOR, FaceIx::DOWN_WARD),
            Resolve,
            turn_up(VINDICATOR),
            ME.x(1),
            ME.target_count(1),
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.has(Zone::Exile, BEARS, 0),
        ]),
    // The ruling: "its leaves the battlefield ability will trigger and do nothing. Then the
    // 'turned face up' ability will resolve and exile the targeted creatures ... indefinitely."
    Scenario::new("The Vindicator that leaves first exiles its X targets for good")
        .interaction(&[MURDER])
        .battlefield(P0, &[PLAINS; 8])
        .permanents(
            P0,
            &[
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
                Permanent::new(SWAMP),
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[VINDICATOR, MURDER])
        .actions(&[
            ME.casts_face(VINDICATOR, FaceIx::DOWN_WARD),
            Resolve,
            turn_up(VINDICATOR),
            ME.x(1),
            ME.target_count(1),
            ME.casts(MURDER),
            ME.targets(VINDICATOR),
            Resolve,
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, VINDICATOR, 1),
            THEM.has(Zone::Exile, BEARS, 1),
            stack(0),
        ]),
];

/// "Disguise {5}{R}. This cost is reduced by {1} for each instant and sorcery card in your
/// graveyard."
pub const REDUCED: &[Scenario] = &[
    Scenario::new("Fugitive Codebreaker's disguise costs less for each instant and sorcery card")
        .battlefield(P0, &[MOUNTAIN; 7])
        .hand(P0, &[CODEBREAKER, VANILLA])
        .graveyard(P0, &[INSTANT, SORCERY, BEARS])
        .graveyard(P1, &[INSTANT])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts_face(CODEBREAKER, FaceIx::DOWN_WARD),
            ME.tapped(MOUNTAIN, 3),
            Resolve,
            turn_up(CODEBREAKER),
            Resolve,
            ME.tapped(MOUNTAIN, 7),
            ME.has(Zone::Graveyard, VANILLA, 1),
            ME.has(Zone::Hand, ISLAND, 3),
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("Fugitive Codebreaker's disguise cost never loses its red mana")
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[CODEBREAKER])
        .graveyard(P0, &[INSTANT, INSTANT, INSTANT, SORCERY, SORCERY, SORCERY])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts_face(CODEBREAKER, FaceIx::DOWN_WARD),
            Resolve,
            turn_up(CODEBREAKER),
            Resolve,
            ME.tapped(MOUNTAIN, 4),
            ME.has_cards(Zone::Hand, 3),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BRANCH, LAND),
    (WEAPON, EQUIPMENT),
    (SMUGGLER, FIXED),
    (WARDEN, COUNTED),
    (VINDICATOR, X_COST),
    (CODEBREAKER, REDUCED),
];
