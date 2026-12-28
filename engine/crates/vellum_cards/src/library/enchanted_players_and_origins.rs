//! What an Aura's static abilities say of the player it enchants ([CR 303.4b]): "The object or
//! player an Aura is attached to is called enchanted." With it, an Aura that returns transformed to
//! enchant a player, a spell told by the hand it was cast from, and a land card told by the land
//! types it shares.
//! Archnemesis drains that player as they are attacked.
//!
//! [CR 303.4b]: https://yawgatog.com/resources/magic-rules/#R3034b

use vellum_card::{Castings, FaceIx};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::POD;
use crate::{names, props};

const CURSE: &str = names::CURSE_OF_HOSPITALITY;
const SURVEILLANCE: &str = names::CURSE_OF_SURVEILLANCE;
const RESONATOR: &str = names::STRIONIC_RESONATOR;
const GRACE: &str = names::RADIANT_GRACE;
const WASH: &str = names::WASH_AWAY;
const SHAMAN: &str = names::HIVEHEART_SHAMAN;
const NEMESIS: &str = names::ARCHNEMESIS;
const SWAMP: &str = names::SWAMP;
const BEARS: &str = names::GRIZZLY_BEARS;
const ELVES: &str = names::LLANOWAR_ELVES;
const FIREBOLT: &str = names::FIREBOLT;
const THINK_TWICE: &str = names::THINK_TWICE;
const CONTORTION: &str = names::SPATIAL_CONTORTION;
const TWINCAST: &str = names::TWINCAST;
const TUNDRA: &str = props::NONBASIC_LAND.card;
const VANILLA: &str = props::VANILLA.card;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const FOREST: &str = names::FOREST;

const fn attacks(defender: Player) -> Action {
    Player(P0).answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

/// Of two creatures, each blocked by an Elves, the one that attacks the enchanted player tramples
/// over it for 1, and only its damage exiles a card. The other attacks a player whom nothing
/// enchants, and deals none.
const ENCHANTED_PLAYER_ONLY: &[Scenario] = &[POD
    .titled("Curse of Hospitality gives trample against the enchanted player alone")
    .interaction(&[
        ELVES,
        names::ADELINE_RESPLENDENT_CATHAR,
        names::URZA_LORD_HIGH_ARTIFICER,
        names::REKI_THE_HISTORY_OF_KAMIGAWA,
    ])
    .battlefield(P0, &[BEARS, VANILLA, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .battlefield(P1, &[ELVES])
    .battlefield(P2, &[ELVES])
    .library(P1, &[PLAINS, PLAINS])
    .library(P2, &[FOREST, PLAINS])
    .hand(P0, &[CURSE])
    .actions(&[
        Player(P0).casts(CURSE),
        Player(P0).targets_player(Player(P2)),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        Player(P0).passes(),
        Player(P0).attacks_with(BEARS),
        attacks(Player(P1)),
        Player(P0).attacks_with(VANILLA),
        attacks(Player(P2)),
        Player(P1).chooses(DecisionKind::Blocker, ELVES),
        Player(P2).chooses(DecisionKind::Blocker, ELVES),
        advance_to(1, TurnStep::PostcombatMain),
        Player(P1).life(40),
        Player(P2).life(39),
        Player(P1).has_cards(Zone::Exile, 0),
        Player(P2).has(Zone::Exile, FOREST, 1),
        // The creature's controller plays the enchanted player's card.
        Player(P0).plays(FOREST),
        Player(P0).controls(FOREST, 1),
    ])];

/// The Aura returns with its back face up under its controller's control, enchanting the opponent:
/// that player's creatures enter tapped, their lands and its controller's creatures do not.
const RETURNS_TO_ENCHANT_A_PLAYER: &[Scenario] = &[Scenario::new(
    "Radiant Grace returns transformed and taps the enchanted opponent's entering creatures",
)
.interaction(&[FIREBOLT])
.battlefield(P0, &[VANILLA, PLAINS, MOUNTAIN, FOREST, FOREST])
.hand(P0, &[GRACE, FIREBOLT, BEARS])
.battlefield(P1, &[FOREST])
.hand(P1, &[FOREST, BEARS])
.library(P1, &[ISLAND, ISLAND])
.actions(&[
    ME.casts(GRACE),
    Resolve,
    ME.pt(VANILLA, 3, 1),
    ME.casts(FIREBOLT),
    ME.targets(VANILLA),
    Resolve,
    Resolve,
    ME.controls("Radiant Restraints", 1),
    THEM.controls("Radiant Restraints", 0),
    ME.casts(BEARS),
    Resolve,
    ME.controls(BEARS, 1),
    ME.tapped(BEARS, 0),
    advance_to(2, TurnStep::PrecombatMain),
    THEM.plays(FOREST),
    THEM.tapped(FOREST, 0),
    THEM.casts(BEARS),
    Resolve,
    THEM.tapped(BEARS, 1),
])];

/// The spell its owner cast from their graveyard is the only target: the one cast from their hand
/// is not, so nothing is asked.
const CAST_FROM_A_GRAVEYARD: &[Scenario] = &[
    Scenario::new("Wash Away counters a flashed back spell and not one cast from a hand")
        .interaction(&[FIREBOLT, THINK_TWICE])
        .battlefield(P0, &[MOUNTAIN, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[FIREBOLT])
        .graveyard(P0, &[THINK_TWICE])
        .library(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[WASH])
        .actions(&[
            ME.casts(FIREBOLT),
            ME.targets_player(THEM),
            Action::Cast {
                player: P0,
                card: THINK_TWICE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            THEM.casts(WASH),
            Resolve,
            ME.has(Zone::Exile, THINK_TWICE, 1),
            ME.has_cards(Zone::Hand, 0),
            THEM.life(18),
        ]),
    // A copy of a spell isn't cast (see CR 707.10), so it was cast from nobody's hand.
    Scenario::new("Wash Away counters the copy of a spell cast from a hand")
        .interaction(&[FIREBOLT, TWINCAST])
        .battlefield(P0, &[MOUNTAIN, ISLAND, ISLAND])
        .hand(P0, &[FIREBOLT, TWINCAST])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[WASH])
        .actions(&[
            ME.casts(FIREBOLT),
            ME.targets_player(THEM),
            ME.casts(TWINCAST),
            Resolve,
            ME.targets_player(THEM),
            THEM.casts(WASH),
            Resolve,
            THEM.life(18),
            ME.has(Zone::Graveyard, FIREBOLT, 1),
        ]),
];

/// Tundra is a Plains and an Island, so neither basic land of those types is found, and a land with
/// no land type shares none.
const SHARED_LAND_TYPES: &[Scenario] =
    &[
        Scenario::new(
            "Hiveheart Shaman finds a basic land that shares no type with a nonbasic one",
        )
        .battlefield(P0, &[SHAMAN, TUNDRA])
        .library(P0, &[PLAINS, ISLAND, names::WASTES, FOREST, TUNDRA])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SHAMAN),
            Resolve,
            ME.yes(),
            // Wastes and Forest, or finding nothing.
            ME.deciding(DecisionKind::ChooseUpTo, 3),
            ME.picks_up_to(FOREST),
            ME.controls(FOREST, 1),
            ME.tapped(FOREST, 0),
        ]),
    ];

/// "Mana as though it were mana of any color" pays the green of one exiled card, but not the `{C}`
/// of the other (see CR 107.4c).
const ANY_COLOR: &[Scenario] = &[
    Scenario::new("Curse of Hospitality lets red mana pay for the exiled card's green")
        .battlefield(
            P0,
            &[VANILLA, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[CURSE])
        .library(P1, &[BEARS, PLAINS])
        .actions(&[
            ME.casts(CURSE),
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VANILLA),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Exile, BEARS, 1),
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: BEARS,
                available: true,
            }),
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Curse of Hospitality lets no red mana pay for the exiled card's {C}")
        .interaction(&[CONTORTION])
        .battlefield(
            P0,
            &[VANILLA, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[CURSE])
        .library(P1, &[CONTORTION, PLAINS])
        .actions(&[
            ME.casts(CURSE),
            ME.targets_player(THEM),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(VANILLA),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Exile, CONTORTION, 1),
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Exile,
                card: CONTORTION,
                available: false,
            }),
        ]),
];

const COMMANDERS: &[&str] = &[
    names::ADELINE_RESPLENDENT_CATHAR,
    names::URZA_LORD_HIGH_ARTIFICER,
    names::REKI_THE_HISTORY_OF_KAMIGAWA,
];

/// "That player" is the one whose upkeep it is, whom neither the ability nor a copy of it may
/// target. The copy, whose controller chooses new targets, carries the same player.
const OTHER_THAN_THAT_PLAYER: &[Scenario] = &[
    POD.titled("Curse of Surveillance targets every player but the enchanted one")
        .interaction(COMMANDERS)
        .battlefield(P0, &[ISLAND; 5])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .library(P2, &[FOREST, FOREST])
        .hand(P0, &[SURVEILLANCE])
        .actions(&[
            Player(P0).casts(SURVEILLANCE),
            Player(P0).targets_player(Player(P1)),
            Resolve,
            advance_to(1, TurnStep::End),
            Player(P0).passes(),
            // None, one or both of P0 and P2.
            Player(P0).deciding(DecisionKind::TargetCount, 3),
            Player(P0).target_count(2),
            Player(P0).targets_player(Player(P0)),
            Resolve,
            Player(P0).has_cards(Zone::Hand, 1),
            Player(P1).has_cards(Zone::Hand, 0),
            Player(P2).has_cards(Zone::Hand, 1),
        ]),
    POD.titled("a copy of Curse of Surveillance's ability can't target the enchanted player")
        .interaction(&[
            RESONATOR,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, RESONATOR,
            ],
        )
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .library(P2, &[FOREST, FOREST])
        .hand(P0, &[SURVEILLANCE])
        .actions(&[
            Player(P0).casts(SURVEILLANCE),
            Player(P0).targets_player(Player(P2)),
            Resolve,
            advance_to(2, TurnStep::End),
            Player(P1).passes(),
            Player(P0).target_count(1),
            Player(P0).targets_player(Player(P0)),
            Player(P0).activates(RESONATOR, 0),
            Resolve,
            // The same target or P1.
            Player(P0).deciding(DecisionKind::Target, 2),
            Player(P0).targets_player(Player(P1)),
            Resolve,
            Resolve,
            Player(P0).has_cards(Zone::Hand, 1),
            Player(P1).has_cards(Zone::Hand, 2),
            Player(P2).has_cards(Zone::Hand, 0),
        ]),
];

/// "Whenever you attack enchanted player, that player loses 2 life. You draw a card and gain 2
/// life." (see CR 508.3e).
const DRAINS_THE_ENCHANTED_PLAYER: &[Scenario] =
    &[
        Scenario::new("Archnemesis drains the player it enchants as they are attacked")
            .battlefield(P0, &[BEARS, ISLAND, SWAMP, SWAMP])
            .hand(P0, &[NEMESIS])
            .actions(&[
                ME.casts(NEMESIS),
                Resolve,
                ME.passes(),
                ME.attacks_with(BEARS),
                Resolve,
                THEM.life(18),
                ME.life(22),
                ME.controls(NEMESIS, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (CURSE, ENCHANTED_PLAYER_ONLY),
    (CURSE, ANY_COLOR),
    (SURVEILLANCE, OTHER_THAN_THAT_PLAYER),
    (GRACE, RETURNS_TO_ENCHANT_A_PLAYER),
    (WASH, CAST_FROM_A_GRAVEYARD),
    (SHAMAN, SHARED_LAND_TYPES),
    (NEMESIS, DRAINS_THE_ENCHANTED_PLAYER),
];
