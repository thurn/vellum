//! Which colors a player must spend on X and which symbols a reduction can remove, mana for a
//! creature type chosen among a printed list, and a permanent that becomes the color of its mana.

use crate::{names, props};
use vellum_card::{Colors, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::prelude::{
    Action, Assertion, ME, P0, P1, Resolve, Scenario, THEM, advance_to,
};

const RATS: &str = names::CRYPT_RATS;
const MOROPHON: &str = names::MOROPHON_THE_BOUNDLESS;
const GOBLIN: &str = names::RAGING_GOBLIN;
const COLOSSUS: &str = names::CHAMELEON_COLOSSUS;
const SHEPHERD: &str = names::MYCOID_SHEPHERD;
const FIRE: &str = names::TARFIRE;
const REALMS: &str = names::ECLIPSED_REALMS;
const WICKERMAW: &str = names::FORAGING_WICKERMAW;
const BOLT: &str = names::LIGHTNING_BOLT;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const BEARS: &str = props::GREEN_CREATURE.card;

/// "Spend only black mana on X." The Island cannot raise X to three.
pub const RESTRICTED_X: &[Scenario] =
    &[
        Scenario::new("Only the two Swamps fund X for damage to each creature and player")
            .battlefield(P0, &[RATS, names::SWAMP, names::SWAMP, names::ISLAND])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.activates(RATS, 0),
                ME.deciding(DecisionKind::X, 3),
                ME.x(2),
                ME.tapped(names::SWAMP, 2),
                ME.tapped(names::ISLAND, 0),
                Resolve,
                ME.life(18),
                THEM.life(18),
                ME.has(Zone::Graveyard, RATS, 1),
                THEM.has(Zone::Graveyard, BEARS, 1),
            ]),
    ];

/// Only colored mana is reduced. A changeling has the chosen type, and so does a kindred
/// instant with that subtype even though it is not a creature spell.
pub const MATCHING_COLORS: &[Scenario] = &[
    Scenario::new("A changeling costing {2}{G}{G} still costs {2}{G} after choosing Goblin")
        .interaction(&[COLOSSUS, GOBLIN])
        .hand(P0, &[MOROPHON, COLOSSUS])
        .battlefield(P0, &[FOREST; 10])
        // Give the chooser a named type besides the two changelings' printed type.
        .battlefield(P1, &[GOBLIN])
        .actions(&[
            ME.casts(MOROPHON),
            Resolve,
            ME.chooses_named("Goblin"),
            ME.pt(MOROPHON, 6, 6),
            THEM.pt(GOBLIN, 1, 1),
            ME.casts(COLOSSUS),
            ME.tapped(FOREST, 10),
            Resolve,
            ME.pt(COLOSSUS, 5, 5),
        ]),
    Scenario::new("The chosen Fungus costs {1}{G} and the Goblin spell still needs red")
        .interaction(&[SHEPHERD, FIRE])
        .hand(P0, &[MOROPHON, SHEPHERD, FIRE])
        .battlefield(P0, &[FOREST; 9])
        .actions(&[
            ME.casts(MOROPHON),
            Resolve,
            ME.chooses_named("Fungus"),
            Action::assert(Assertion::CastAvailable {
                player: P0,
                zone: Zone::Hand,
                card: FIRE,
                available: false,
            }),
            ME.casts(SHEPHERD),
            ME.tapped(FOREST, 9),
            Resolve,
            ME.pt(SHEPHERD, 6, 5),
        ]),
    Scenario::new("A Goblin kindred instant costs no mana after choosing Goblin")
        .interaction(&[FIRE])
        .hand(P0, &[MOROPHON, FIRE])
        .battlefield(P0, &[FOREST; 7])
        .actions(&[
            ME.casts(MOROPHON),
            Resolve,
            ME.chooses_named("Goblin"),
            ME.casts(FIRE),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
        ]),
];

/// "As this land enters, choose Elemental, Elf, ..., or Treefolk." No other type is offered. A
/// kindred instant has the chosen type though it is no creature spell.
pub const LISTED_TYPE: &[Scenario] =
    &[
        Scenario::new("Mana for a spell of the chosen type casts a Goblin kindred instant")
            .interaction(&[FIRE, BOLT])
            .hand(P0, &[REALMS, FIRE, BOLT])
            .actions(&[
                ME.plays(REALMS),
                ME.chooses_named("Goblin"),
                Action::assert(Assertion::CastAvailable {
                    player: P0,
                    zone: Zone::Hand,
                    card: BOLT,
                    available: false,
                }),
                ME.casts(FIRE),
                ME.targets_player(THEM),
                ME.tapped(REALMS, 1),
                Resolve,
                THEM.life(18),
            ]),
    ];

/// "{1}: Add one mana of any color. This creature becomes that color until end of turn. Activate
/// only once each turn." The color is asked for once, before the creature changes.
pub const COLOR_OF_THE_MANA: &[Scenario] =
    &[
        Scenario::new("The creature is red for a turn, colorless as the next begins, then blue")
            .battlefield(P0, &[WICKERMAW, ISLAND, ISLAND])
            .library(P0, &[ISLAND; 3])
            .actions(&[
                ME.activates(WICKERMAW, 1),
                ME.chooses_color(Colors::RED),
                ME.mana(ManaColor::Red, 1),
                ME.colored(Zone::Battlefield, WICKERMAW, Colors::RED),
                ME.can_activate(WICKERMAW, false),
                ME.passes(),
                ME.done_attacking(),
                advance_to(2, TurnStep::PrecombatMain),
                ME.colored(Zone::Battlefield, WICKERMAW, Colors::NONE),
                advance_to(3, TurnStep::PrecombatMain),
                ME.plays(ISLAND),
                ME.activates(WICKERMAW, 1),
                ME.chooses_color(Colors::BLUE),
                ME.mana(ManaColor::Blue, 1),
                ME.colored(Zone::Battlefield, WICKERMAW, Colors::BLUE),
            ]),
    ];

pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RATS, RESTRICTED_X),
    (MOROPHON, MATCHING_COLORS),
    (REALMS, LISTED_TYPE),
    (WICKERMAW, COLOR_OF_THE_MANA),
];
