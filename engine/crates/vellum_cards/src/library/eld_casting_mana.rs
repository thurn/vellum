//! A target compared with the number of cards in its own controller's graveyard (Drown in the
//! Loch), one mana of each color among permanents you control (Faeburrow Elder), free casts
//! limited by how many lands you control (Fires of Invention) and a mode chosen at random as a
//! trigger is put on the stack (Outlaws' Merriment).

use vellum_card::{Castings, Colors, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const DROWN: &str = names::DROWN_IN_THE_LOCH;
const ELDER: &str = names::FAEBURROW_ELDER;
const FIRES: &str = names::FIRES_OF_INVENTION;
const MERRIMENT: &str = names::OUTLAWS_MERRIMENT;
const BOLT: &str = names::LIGHTNING_BOLT;
const DRAGON: &str = names::SHIVAN_DRAGON;
const BEARS: &str = props::GREEN_CREATURE.card;
const CREATURE: &str = props::VANILLA.card;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const WARRIOR: &str = "Human Warrior Token";
const PIKER: &str = names::GOBLIN_PIKER;
const GROWTH: &str = names::GIANT_GROWTH;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const WILDS: &str = names::EVOLVING_WILDS;

const fn can_cast(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card,
        available,
    })
}

const fn free(card: &'static str) -> Action {
    Action::Cast {
        player: P0,
        card,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_free(),
    }
}

/// "With mana value less than or equal to the number of cards in its controller's graveyard."
/// Only one mode has a legal target in each, so the mode and the target are chosen unasked.
pub const GRAVEYARD_SIZE: &[Scenario] = &[
    // The creature's mana value is 2, and its controller has two cards there.
    Scenario::new("a creature is destroyed where its controller's graveyard is large enough")
        .battlefield(P0, &[ISLAND, SWAMP])
        .hand(P0, &[DROWN])
        .battlefield(P1, &[CREATURE])
        .graveyard(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(DROWN),
            Resolve,
            THEM.has(Zone::Graveyard, CREATURE, 1),
        ]),
    // The caster's own graveyard says nothing of the other player's creature. The Island in hand
    // gives its owner priority to be asked at.
    Scenario::new("the caster's graveyard does not count for another player's creature")
        .battlefield(P0, &[ISLAND, SWAMP])
        .hand(P0, &[DROWN, ISLAND])
        .graveyard(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[CREATURE])
        .graveyard(P1, &[ISLAND])
        .actions(&[can_cast(DROWN, false)]),
    Scenario::new("a spell is countered where its controller's graveyard is large enough")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, SWAMP])
        .hand(P0, &[DROWN])
        .battlefield(P1, &[names::FOREST, names::FOREST])
        .hand(P1, &[BEARS])
        .graveyard(P1, &[ISLAND, ISLAND])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(DROWN),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(BEARS, 0),
        ]),
];

/// "For each color among permanents you control, add one mana of that color."
pub const EACH_COLOR: &[Scenario] = &[
    // Green and white from the Elder, counted once each beside a green creature, and red. One tap
    // pays for a red, a green and a white spell, and there is no second green mana.
    Scenario::new("one mana of each color among your permanents, once however many share it")
        .battlefield(P0, &[ELDER, BEARS, PIKER])
        .hand(P0, &[BOLT, GROWTH, GROWTH, SWORDS])
        .interaction(&[PIKER, BOLT, GROWTH, SWORDS])
        .actions(&[
            ME.pt(ELDER, 3, 3),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(GROWTH),
            ME.targets(ELDER),
            can_cast(GROWTH, false),
            ME.casts(SWORDS),
            ME.targets(PIKER),
            ME.tapped(ELDER, 1),
        ]),
    Scenario::new("another player's permanents add no color")
        .battlefield(P0, &[ELDER])
        .hand(P0, &[BOLT, ISLAND])
        .battlefield(P1, &[PIKER])
        .interaction(&[PIKER, BOLT])
        .actions(&[
            ME.pt(ELDER, 2, 2),
            ME.colored(Zone::Battlefield, ELDER, Colors::GREEN.union(Colors::WHITE)),
            can_cast(BOLT, false),
        ]),
];

/// "You may cast spells with mana value less than or equal to the number of lands you control
/// without paying their mana costs", beside the limits on when and how often.
pub const FREE_BY_LANDS: &[Scenario] = &[
    Scenario::new("two spells are cast free with mana values up to the lands you control")
        .interaction(&[BOLT, DRAGON])
        .battlefield(P0, &[FIRES, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BEARS, BOLT, BOLT, DRAGON, MOUNTAIN])
        .actions(&[
            can_cast(DRAGON, false),
            free(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            free(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.tapped(MOUNTAIN, 0),
            can_cast(BOLT, false),
        ]),
    // The Wilds can be activated at any time, so its owner has priority on the other turn.
    Scenario::new("no spell is cast on another player's turn")
        .interaction(&[BOLT, WILDS])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[FIRES, MOUNTAIN, MOUNTAIN, WILDS])
        .hand(P0, &[BOLT])
        .hand(P1, &[BEARS])
        .battlefield(P1, &[names::FOREST, names::FOREST])
        .actions(&[THEM.casts(BEARS), can_cast(BOLT, false)]),
];

/// "Choose one at random." With this seed the Warrior is chosen.
pub const AT_RANDOM: &[Scenario] =
    &[
        Scenario::new("a mode is chosen at random as the upkeep trigger is put on the stack")
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[MERRIMENT])
            .library(P0, &[ISLAND, ISLAND])
            .seed(1)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.controls(WARRIOR, 1),
                ME.token_pt(WARRIOR, 3, 1),
            ]),
    ];

pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DROWN, GRAVEYARD_SIZE),
    (ELDER, EACH_COLOR),
    (FIRES, FREE_BY_LANDS),
    (MERRIMENT, AT_RANDOM),
];
