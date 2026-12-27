//! What a permanent with disguise does as it is turned face up, and what turning it up costs: any
//! permanent card may have disguise
//! ([CR 702.168c](https://yawgatog.com/resources/magic-rules/#R702168c)), an ability is applied as
//! its permanent is turned up ([CR 708.11](https://yawgatog.com/resources/magic-rules/#R70811)),
//! the cost may have an {X}
//! ([CR 107.3d](https://yawgatog.com/resources/magic-rules/#R1073d)), and it may be reduced
//! ([CR 118.7a](https://yawgatog.com/resources/magic-rules/#R1187a)). Also abilities that follow
//! another permanent being turned face up, and cards that return to the battlefield face down
//! ([CR 708.3](https://yawgatog.com/resources/magic-rules/#R7083)).

use vellum_card::{Colors, CounterKind, DecisionKind, FaceIx, ManaColor, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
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
const RAPTOR: &str = names::DEATHMIST_RAPTOR;
const AMBUSHERS: &str = names::SALT_ROAD_AMBUSHERS;
const SHORECRASHER: &str = names::SHORECRASHER_ELEMENTAL;
/// A 3/1 flier with megamorph {3}{U}.
const INTERCEPTOR: &str = names::OJUTAI_INTERCEPTOR;
/// A 2/1 flier with megamorph {1}{U}, whose own trigger needs a spell to target.
const DANCER: &str = names::STRATUS_DANCER;
/// "Exile target card from a graveyard."
const CREMATE: &str = names::CREMATE;
/// "Return target creature card from your graveyard to your hand."
const REVIVAL: &str = names::SOULLESS_REVIVAL;
/// "Discard a card: This creature gains flying until end of turn."
const IMP: &str = names::PUTRID_IMP;
/// "Target artifact or creature becomes a copy of another target artifact or creature."
const POLYMORPH: &str = names::TRUE_POLYMORPH;
/// "Gain control of target creature until end of turn."
const BORROW: &str = names::TURN_AGAINST;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const VANILLA: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const INSTANT: &str = props::INSTANT.card;
const SORCERY: &str = props::SORCERY.card;
const ARTIFACT: &str = props::ARTIFACT.card;

/// Player 0 turns `card` face up.
const fn turn_up(card: &'static str) -> Action {
    Action::TurnFaceUp { player: P0, card }
}

/// Player 0 takes the option at `place` of "[this] or [that]".
const fn takes(place: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n: place })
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

/// "Whenever a permanent you control is turned face up, you may return this card from your
/// graveyard to the battlefield face up or face down."
pub const RETURNED: &[Scenario] = &[
    Scenario::new("Deathmist Raptor returns beside a trigger that has no target")
        .interaction(&[DANCER])
        .battlefield(P0, &[ISLAND; 5])
        .hand(P0, &[DANCER])
        .graveyard(P0, &[RAPTOR])
        .actions(&[
            ME.casts_face(DANCER, FaceIx::DOWN),
            Resolve,
            turn_up(DANCER),
            ME.chooses(DecisionKind::TriggerOrder, RAPTOR),
            stack(1),
            Resolve,
            ME.yes(),
            takes(0),
            ME.face_down(RAPTOR, 0),
            ME.pt(RAPTOR, 3, 3),
            ME.has(Zone::Graveyard, RAPTOR, 0),
        ]),
    Scenario::new("Deathmist Raptor returns face up when another creature is turned face up")
        .interaction(&[INTERCEPTOR])
        .battlefield(P0, &[ISLAND; 7])
        .hand(P0, &[INTERCEPTOR])
        .graveyard(P0, &[RAPTOR])
        .actions(&[
            ME.casts_face(INTERCEPTOR, FaceIx::DOWN),
            Resolve,
            turn_up(INTERCEPTOR),
            stack(1),
            Resolve,
            ME.yes(),
            takes(0),
            ME.face_down(RAPTOR, 0),
            ME.pt(RAPTOR, 3, 3),
            ME.has(Zone::Graveyard, RAPTOR, 0),
        ]),
    // It is a plain 2/2 with no counter until its megamorph cost is paid.
    Scenario::new("Deathmist Raptor returned face down is turned up for its megamorph cost")
        .interaction(&[INTERCEPTOR])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, FOREST, FOREST,
                FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .hand(P0, &[INTERCEPTOR])
        .graveyard(P0, &[RAPTOR])
        .actions(&[
            ME.casts_face(INTERCEPTOR, FaceIx::DOWN),
            Resolve,
            turn_up(INTERCEPTOR),
            Resolve,
            ME.yes(),
            takes(1),
            ME.face_down(RAPTOR, 1),
            ME.pt(RAPTOR, 2, 2),
            ME.counters(RAPTOR, CounterKind::PlusOne, 0),
            turn_up(RAPTOR),
            ME.face_down(RAPTOR, 0),
            ME.counters(RAPTOR, CounterKind::PlusOne, 1),
            ME.pt(RAPTOR, 4, 4),
        ]),
    // The ruling: "You may also choose to leave it in the graveyard."
    Scenario::new("Deathmist Raptor may stay in the graveyard")
        .interaction(&[INTERCEPTOR])
        .battlefield(P0, &[ISLAND; 7])
        .hand(P0, &[INTERCEPTOR])
        .graveyard(P0, &[RAPTOR])
        .actions(&[
            ME.casts_face(INTERCEPTOR, FaceIx::DOWN),
            Resolve,
            turn_up(INTERCEPTOR),
            Resolve,
            ME.no(),
            stack(0),
            ME.has(Zone::Graveyard, RAPTOR, 1),
            ME.controls(RAPTOR, 0),
        ]),
    Scenario::new("Two Deathmist Raptors in the graveyard each return a way of their own")
        .interaction(&[INTERCEPTOR])
        .battlefield(P0, &[ISLAND; 7])
        .hand(P0, &[INTERCEPTOR])
        .graveyard(P0, &[RAPTOR, RAPTOR])
        .actions(&[
            ME.casts_face(INTERCEPTOR, FaceIx::DOWN),
            Resolve,
            turn_up(INTERCEPTOR),
            stack(2),
            Resolve,
            ME.yes(),
            takes(1),
            ME.face_down(RAPTOR, 1),
            Resolve,
            ME.yes(),
            takes(0),
            ME.face_down(RAPTOR, 1),
            ME.controls(RAPTOR, 2),
            ME.has(Zone::Graveyard, RAPTOR, 0),
        ]),
    Scenario::new("Deathmist Raptor stays put when an opponent's creature is turned face up")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P1, &[FOREST; 2])
        .permanents(P1, &[Permanent::new(BEARS).manifested()])
        .graveyard(P0, &[RAPTOR])
        .actions(&[
            Action::TurnFaceUp {
                player: P1,
                card: BEARS,
            },
            THEM.face_down(BEARS, 0),
            stack(0),
            ME.has(Zone::Graveyard, RAPTOR, 1),
        ]),
    Scenario::new("Deathmist Raptor exiled in response does not return")
        .interaction(&[CREMATE])
        .battlefield(P0, &[FOREST; 2])
        .permanents(P0, &[Permanent::new(BEARS).manifested()])
        .graveyard(P0, &[RAPTOR])
        .battlefield(P1, &[SWAMP])
        .hand(P1, &[CREMATE])
        .actions(&[
            turn_up(BEARS),
            THEM.casts(CREMATE),
            Resolve,
            ME.has(Zone::Exile, RAPTOR, 1),
            stack(0),
            ME.has(Zone::Exile, RAPTOR, 1),
            ME.controls(RAPTOR, 0),
        ]),
    // It is a new object in the graveyard (CR 400.7), which the ability doesn't find.
    Scenario::new("Deathmist Raptor that left the graveyard and came back does not return")
        .interaction(&[REVIVAL, IMP])
        .battlefield(P0, &[FOREST, FOREST, SWAMP, SWAMP, IMP])
        .permanents(P0, &[Permanent::new(BEARS).manifested()])
        .graveyard(P0, &[RAPTOR])
        .hand(P0, &[REVIVAL])
        .actions(&[
            turn_up(BEARS),
            ME.casts(REVIVAL),
            Resolve,
            ME.has(Zone::Hand, RAPTOR, 1),
            ME.activates(IMP, 0),
            Resolve,
            ME.has(Zone::Graveyard, RAPTOR, 1),
            stack(1),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, RAPTOR, 1),
            ME.controls(RAPTOR, 0),
        ]),
];

/// "Whenever another permanent you control is turned face up, if it's a creature, put two +1/+1
/// counters on it."
pub const REWARDED: &[Scenario] = &[
    Scenario::new("Salt Road Ambushers puts two counters on another creature turned face up")
        .interaction(&[INTERCEPTOR])
        .battlefield(
            P0,
            &[
                AMBUSHERS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[INTERCEPTOR])
        .actions(&[
            ME.casts_face(INTERCEPTOR, FaceIx::DOWN),
            Resolve,
            turn_up(INTERCEPTOR),
            stack(1),
            Resolve,
            // With the one of its megamorph.
            ME.counters(INTERCEPTOR, CounterKind::PlusOne, 3),
            ME.pt(INTERCEPTOR, 6, 4),
            ME.counters(AMBUSHERS, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Two Salt Road Ambushers each put two counters on the creature")
        .interaction(&[INTERCEPTOR])
        .battlefield(
            P0,
            &[
                AMBUSHERS, AMBUSHERS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[INTERCEPTOR])
        .actions(&[
            ME.casts_face(INTERCEPTOR, FaceIx::DOWN),
            Resolve,
            turn_up(INTERCEPTOR),
            Resolve,
            Resolve,
            ME.counters(INTERCEPTOR, CounterKind::PlusOne, 5),
        ]),
    Scenario::new("Salt Road Ambushers turned face up itself has only its megamorph counter")
        .battlefield(P0, &[FOREST; 8])
        .hand(P0, &[AMBUSHERS])
        .actions(&[
            ME.casts_face(AMBUSHERS, FaceIx::DOWN),
            Resolve,
            turn_up(AMBUSHERS),
            stack(0),
            ME.counters(AMBUSHERS, CounterKind::PlusOne, 1),
            ME.pt(AMBUSHERS, 4, 4),
            ME.tapped(FOREST, 8),
        ]),
    // Its own ability triggers, and that of the Ambushers does not (CR 603.4).
    Scenario::new("Salt Road Ambushers ignores a land turned face up")
        .interaction(&[BRANCH])
        .battlefield(P0, &[AMBUSHERS, ISLAND, ISLAND, ISLAND])
        .permanents(P0, &[Permanent::new(BRANCH).face_down()])
        .actions(&[
            turn_up(BRANCH),
            stack(1),
            Resolve,
            ME.chooses_color(Colors::RED),
            stack(0),
            ME.creature(BRANCH, false),
            ME.counters(BRANCH, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Salt Road Ambushers gives no counters to what has stopped being a creature")
        .interaction(&[POLYMORPH])
        .battlefield(P0, &[AMBUSHERS, FOREST, FOREST, ARTIFACT])
        .permanents(P0, &[Permanent::new(BEARS).manifested()])
        .battlefield(P1, &[ISLAND; 6])
        .hand(P1, &[POLYMORPH])
        .actions(&[
            turn_up(BEARS),
            THEM.casts(POLYMORPH),
            THEM.targets(BEARS),
            THEM.targets(ARTIFACT),
            Resolve,
            ME.controls(ARTIFACT, 2),
            stack(0),
            ME.counters(ARTIFACT, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Salt Road Ambushers puts counters on a creature its controller has borrowed")
        .interaction(&[BORROW])
        .battlefield(
            P0,
            &[
                AMBUSHERS, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, MOUNTAIN,
            ],
        )
        .permanents(P1, &[Permanent::new(BEARS).manifested()])
        .hand(P0, &[BORROW])
        .actions(&[
            ME.casts(BORROW),
            ME.targets(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            turn_up(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 2),
        ]),
];

/// "{U}: Exile this creature, then return it to the battlefield face down under its owner's
/// control." and "{1}: This creature gets +1/-1 or -1/+1 until end of turn."
pub const HIDDEN_AGAIN: &[Scenario] = &[
    Scenario::new("Shorecrasher Elemental returns as a new face-down creature with no counters")
        .battlefield(P0, &[ISLAND; 6])
        .permanents(
            P0,
            &[Permanent::new(SHORECRASHER).counters(CounterKind::PlusOne, 2)],
        )
        .actions(&[
            ME.activates(SHORECRASHER, 0),
            Resolve,
            ME.face_down(SHORECRASHER, 1),
            ME.pt(SHORECRASHER, 2, 2),
            ME.counters(SHORECRASHER, CounterKind::PlusOne, 0),
            turn_up(SHORECRASHER),
            ME.counters(SHORECRASHER, CounterKind::PlusOne, 1),
            ME.pt(SHORECRASHER, 4, 4),
            ME.tapped(ISLAND, 6),
        ]),
    Scenario::new("A borrowed Shorecrasher Elemental returns under its owner's control")
        .interaction(&[BORROW])
        .battlefield(
            P0,
            &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND],
        )
        .battlefield(P1, &[SHORECRASHER])
        .hand(P0, &[BORROW])
        .actions(&[
            ME.casts(BORROW),
            Resolve,
            ME.controls(SHORECRASHER, 1),
            ME.activates(SHORECRASHER, 0),
            Resolve,
            ME.controls(SHORECRASHER, 0),
            THEM.face_down(SHORECRASHER, 1),
        ]),
    Scenario::new("Shorecrasher Elemental killed in response does not return")
        .interaction(&[MURDER])
        .battlefield(P0, &[SHORECRASHER, ISLAND])
        .battlefield(P1, &[SWAMP; 3])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.activates(SHORECRASHER, 0),
            THEM.casts(MURDER),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, SHORECRASHER, 1),
            ME.controls(SHORECRASHER, 0),
        ]),
    // The ruling: "You choose whether Shorecrasher Elemental gets +1/-1 or -1/+1 as the last
    // activated ability resolves."
    Scenario::new("Shorecrasher Elemental chooses its change as each ability resolves")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[SHORECRASHER, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(SHORECRASHER, 1),
            Resolve,
            takes(0),
            ME.pt(SHORECRASHER, 4, 2),
            ME.activates(SHORECRASHER, 1),
            Resolve,
            takes(1),
            ME.pt(SHORECRASHER, 3, 3),
            ME.activates(SHORECRASHER, 1),
            Resolve,
            takes(1),
            ME.pt(SHORECRASHER, 2, 4),
            advance_to(2, TurnStep::Upkeep),
            ME.pt(SHORECRASHER, 3, 3),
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
    (RAPTOR, RETURNED),
    (AMBUSHERS, REWARDED),
    (SHORECRASHER, HIDDEN_AGAIN),
];
