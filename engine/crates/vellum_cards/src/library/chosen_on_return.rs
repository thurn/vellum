//! A card moved on by the ability of the permanent it was, and a creature put onto the
//! battlefield only until the next end step.

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names::{
    ARASHIN_SOVEREIGN, BLESSED_REINCARNATION, CLOUDSHIFT, CONTROL_MAGIC, FOREST, GHOST_VACUUM,
    GRIZZLY_BEARS, HILL_GIANT, ISLAND, MOUNTAIN, MURDER, PLAINS, SWAMP, SWIFT_WARKITE,
};

/// "When this creature dies, you may put it on your choice of the top or bottom of its owner's
/// library."
pub const PUT_INTO_ITS_OWNERS_LIBRARY: &[Scenario] = &[
    Scenario::new("the player who controlled it may put it on top of its owner's library")
        .interaction(&[CONTROL_MAGIC, MURDER])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[ARASHIN_SOVEREIGN])
        .hand(P0, &[CONTROL_MAGIC, MURDER])
        .library(P1, &[ISLAND])
        .actions(&[
            ME.casts(CONTROL_MAGIC),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            THEM.has(Zone::Graveyard, ARASHIN_SOVEREIGN, 0),
            // Neither player can act, so the game runs on to their draw, which takes it.
            THEM.has(Zone::Hand, ARASHIN_SOVEREIGN, 1),
        ]),
    Scenario::new("its controller may leave it in the graveyard")
        .interaction(&[MURDER])
        .battlefield(P0, &[ARASHIN_SOVEREIGN, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Done),
            ME.has(Zone::Graveyard, ARASHIN_SOVEREIGN, 1),
        ]),
    Scenario::new("a card that left the graveyard before the ability resolves stays where it is")
        .interaction(&[MURDER, GHOST_VACUUM])
        .battlefield(P0, &[ARASHIN_SOVEREIGN, GHOST_VACUUM, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.casts(MURDER),
            Resolve,
            ME.activates(GHOST_VACUUM, 0),
            ME.targets(ARASHIN_SOVEREIGN),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.has(Zone::Exile, ARASHIN_SOVEREIGN, 1),
        ]),
];

/// "Exile target creature an opponent controls. That player reveals cards from the top of their
/// library until a creature card is revealed."
pub const REVEALED_IN_ITS_PLACE: &[Scenario] = &[
    Scenario::new("the creature's controller passes a land and gets the creature below it")
        .interaction(&[HILL_GIANT])
        .battlefield(P0, &[ISLAND; 4])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BLESSED_REINCARNATION])
        .library(P1, &[ISLAND, GRIZZLY_BEARS])
        .actions(&[
            ME.casts(BLESSED_REINCARNATION),
            Resolve,
            THEM.has(Zone::Exile, HILL_GIANT, 1),
            THEM.controls(GRIZZLY_BEARS, 1),
            THEM.controls(ISLAND, 0),
            THEM.has_cards(Zone::Library, 1),
            ME.has(Zone::Exile, BLESSED_REINCARNATION, 1),
        ]),
    Scenario::new("a library with no creature card is shuffled and the target stays exiled")
        .interaction(&[HILL_GIANT])
        .battlefield(P0, &[ISLAND; 4])
        .battlefield(P1, &[HILL_GIANT])
        .hand(P0, &[BLESSED_REINCARNATION])
        .library(P1, &[ISLAND, PLAINS])
        .actions(&[
            ME.casts(BLESSED_REINCARNATION),
            Resolve,
            THEM.has(Zone::Exile, HILL_GIANT, 1),
            THEM.has_cards(Zone::Library, 2),
            THEM.has_cards(Zone::Graveyard, 0),
        ]),
];

/// "You may put a creature card with mana value 3 or less from your hand or graveyard onto the
/// battlefield. ... Return it to your hand at the beginning of the next end step."
pub const PUT_UNTIL_THE_END_STEP: &[Scenario] = &[
    Scenario::new("a creature put from the graveyard goes to the hand at the next end step")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SWIFT_WARKITE])
        .graveyard(P0, &[GRIZZLY_BEARS])
        .actions(&[
            ME.casts(SWIFT_WARKITE),
            Resolve,
            Resolve,
            ME.picks_up_to(GRIZZLY_BEARS),
            ME.controls(GRIZZLY_BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GRIZZLY_BEARS),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Hand, GRIZZLY_BEARS, 1),
        ]),
    Scenario::new("its controller may put no creature onto the battlefield")
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SWIFT_WARKITE, GRIZZLY_BEARS])
        .actions(&[
            ME.casts(SWIFT_WARKITE),
            Resolve,
            Resolve,
            ME.done_picking(),
            ME.controls(GRIZZLY_BEARS, 0),
            ME.has(Zone::Hand, GRIZZLY_BEARS, 1),
        ]),
    Scenario::new("a creature that left and returned stays on the battlefield")
        .interaction(&[CLOUDSHIFT])
        .battlefield(
            P0,
            &[
                SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, PLAINS, FOREST,
            ],
        )
        .hand(P0, &[SWIFT_WARKITE, GRIZZLY_BEARS, CLOUDSHIFT])
        .actions(&[
            ME.casts(SWIFT_WARKITE),
            Resolve,
            Resolve,
            ME.picks_up_to(GRIZZLY_BEARS),
            ME.casts(CLOUDSHIFT),
            ME.targets(GRIZZLY_BEARS),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(GRIZZLY_BEARS, 1),
            ME.has(Zone::Hand, GRIZZLY_BEARS, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ARASHIN_SOVEREIGN, PUT_INTO_ITS_OWNERS_LIBRARY),
    (BLESSED_REINCARNATION, REVEALED_IN_ITS_PLACE),
    (SWIFT_WARKITE, PUT_UNTIL_THE_END_STEP),
];
