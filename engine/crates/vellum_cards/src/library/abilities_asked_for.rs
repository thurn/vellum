//! Cards asked for by an ability they have, a cycling ability ([`vellum_card::Filter::HasCycling`])
//! or mutate ([`vellum_card::Filter::HasMutate`]), protection from odd or even mana values
//! ([`vellum_card::ChosenKind::Parity`]), the rest of a look put into the hand
//! ([`vellum_card::LibraryRest::Hand`]), and restricted mana of one color among some
//! ([`vellum_card::OneColorTerms::colors`]).

use vellum_engine::card::Colors;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const FLARE: &str = names::ZENITH_FLARE;
const MOLOCH: &str = names::ROOTING_MOLOCH;
const SYMBIOTE: &str = names::POLLYWOG_SYMBIOTE;
const VENTURER: &str = names::LAVABRINK_VENTURER;
const ULTIMATUM: &str = names::GENESIS_ULTIMATUM;
const NARSET: &str = names::NARSET_OF_THE_ANCIENT_WAY;

/// "Cycling {1}{R}", a 2/2 for {1}{R}.
const STINGER: &str = names::DRANNITH_STINGER;
/// "Mountaincycling {2}": a typecycling ability is a cycling ability.
const GIGAS: &str = names::HILL_GIGAS;
/// A 4/4 for {3}{G} with a mutate cost of {1}{G}{G}.
const GEMRAZER: &str = names::GEMRAZER;
/// A vanilla 2/2 for {1}{G}.
const BEARS: &str = names::GRIZZLY_BEARS;
const SHOCK: &str = names::SHOCK;
const HAMMER: &str = names::VOLCANIC_HAMMER;
/// "Blaze deals X damage to any target.", for {X}{R}.
const BLAZE: &str = names::BLAZE;
const CANCEL: &str = names::CANCEL;
/// "Pyroclasm deals 2 damage to each creature."
const PYROCLASM: &str = names::PYROCLASM;
/// "When this creature dies, you may have it deal 1 damage to any target.", for {R}.
const ARSONIST: &str = names::GOBLIN_ARSONIST;
const CLONE: &str = names::CLONE;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// A cycling ability is one in the graveyard too, where it can't be activated.
const CARDS_WITH_CYCLING: &[Scenario] =
    &[
        Scenario::new(
            "Zenith Flare counts cycling and typecycling cards in its caster's graveyard",
        )
        .interaction(&[STINGER, GIGAS])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, PLAINS, PLAINS])
        .hand(P0, &[FLARE])
        .graveyard(P0, &[STINGER, STINGER, GIGAS, BEARS])
        .graveyard(P1, &[STINGER])
        .actions(&[
            ME.casts(FLARE),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.life(23),
        ]),
    ];

/// The one card with a cycling ability is the only target, and the card exiled may be played in the controller's
/// next turn.
const EXILED_TO_PLAY: &[Scenario] =
    &[
        Scenario::new("Rooting Moloch lets its controller cast the exiled card on their next turn")
            .interaction(&[STINGER])
            .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[MOLOCH])
            .graveyard(P0, &[STINGER, BEARS])
            .library(P0, &[ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND])
            .actions(&[
                ME.casts(MOLOCH),
                Resolve,
                Resolve,
                ME.has(Zone::Exile, STINGER, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.casts(STINGER),
                Resolve,
                ME.controls(STINGER, 1),
            ]),
    ];

/// A spell has mutate whether or not its mutate cost is paid.
const SPELLS_WITH_MUTATE: &[Scenario] = &[
    Scenario::new("Pollywog Symbiote makes a mutate creature cast for its mana cost cheaper")
        .interaction(&[GEMRAZER])
        .battlefield(P0, &[SYMBIOTE, FOREST, FOREST, FOREST])
        .hand(P0, &[GEMRAZER, SWAMP])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(GEMRAZER),
            Resolve,
            ME.picks(SWAMP),
            ME.has(Zone::Graveyard, SWAMP, 1),
            ME.has(Zone::Hand, ISLAND, 1),
            Resolve,
            ME.controls(GEMRAZER, 1),
        ]),
    Scenario::new("Pollywog Symbiote does nothing for a creature spell without mutate")
        .battlefield(P0, &[SYMBIOTE, FOREST, FOREST])
        .hand(P0, &[BEARS, SWAMP])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            ME.controls(BEARS, 1),
            ME.tapped(FOREST, 2),
            ME.has(Zone::Hand, SWAMP, 1),
            ME.has(Zone::Hand, ISLAND, 0),
        ]),
    Scenario::new("Pollywog Symbiote's trigger resolves after its spell is countered")
        .interaction(&[GEMRAZER, CANCEL])
        .battlefield(P0, &[SYMBIOTE, FOREST, FOREST, FOREST])
        .battlefield(P1, &[ISLAND, ISLAND, ISLAND])
        .hand(P0, &[GEMRAZER, SWAMP])
        .hand(P1, &[CANCEL])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(GEMRAZER),
            THEM.casts(CANCEL),
            Resolve,
            ME.has(Zone::Graveyard, GEMRAZER, 1),
            Resolve,
            ME.picks(SWAMP),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
];

/// The mana value of a spell on the stack counts the value chosen for X.
const ODD_OR_EVEN: &[Scenario] = &[
    Scenario::new("Lavabrink Venturer with odd chosen is a target for an even mana value alone")
        .interaction(&[SHOCK, HAMMER])
        // The Venturer's generic mana may tap two Mountains, and two must stay for the spells.
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[VENTURER, SHOCK, HAMMER])
        .actions(&[
            ME.casts(VENTURER),
            Resolve,
            ME.chooses_named("Odd"),
            ME.casts(SHOCK),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(HAMMER),
            ME.targets(VENTURER),
            Resolve,
            ME.has(Zone::Graveyard, VENTURER, 1),
        ]),
    Scenario::new("Lavabrink Venturer with even chosen reads the X of a spell on the stack")
        .interaction(&[BLAZE])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[VENTURER, BLAZE, BLAZE])
        .actions(&[
            ME.casts(VENTURER),
            Resolve,
            ME.chooses_named("Even"),
            ME.casts(BLAZE),
            ME.x(1),
            ME.deciding(DecisionKind::Target, 2),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(BLAZE),
            ME.x(2),
            ME.deciding(DecisionKind::Target, 3),
            ME.targets(VENTURER),
            Resolve,
            ME.controls(VENTURER, 1),
        ]),
    Scenario::new("Lavabrink Venturer reads a dead Clone by the mana value of what it copied")
        .interaction(&[ARSONIST, CLONE, PYROCLASM])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[ARSONIST])
        .hand(P0, &[VENTURER, CLONE, PYROCLASM])
        .actions(&[
            ME.casts(VENTURER),
            Resolve,
            ME.chooses_named("Even"),
            ME.casts(CLONE),
            Resolve,
            ME.picks_up_to(ARSONIST),
            ME.casts(PYROCLASM),
            Resolve,
            ME.controls(VENTURER, 1),
            ME.has(Zone::Graveyard, CLONE, 1),
            ME.deciding(DecisionKind::Target, 3),
            ME.targets(VENTURER),
            THEM.targets_player(THEM),
            Resolve,
            THEM.yes(),
            THEM.life(19),
            Resolve,
            ME.yes(),
            ME.controls(VENTURER, 1),
        ]),
];

/// Any number may be none, and what is not put onto the battlefield is not revealed.
const THE_REST_TO_HAND: &[Scenario] =
    &[
        Scenario::new("Genesis Ultimatum puts what stays of five cards into the hand")
            .interaction(&[SHOCK])
            .battlefield(
                P0,
                &[FOREST, FOREST, ISLAND, ISLAND, ISLAND, MOUNTAIN, MOUNTAIN],
            )
            .hand(P0, &[ULTIMATUM])
            .library(P0, &[BEARS, SWAMP, SHOCK, PLAINS, BEARS, SHOCK])
            .actions(&[
                ME.casts(ULTIMATUM),
                Resolve,
                ME.picks_up_to(BEARS),
                ME.picks_up_to(SWAMP),
                ME.done_picking(),
                ME.controls(BEARS, 1),
                ME.controls(SWAMP, 1),
                ME.has(Zone::Hand, SHOCK, 1),
                ME.has(Zone::Hand, PLAINS, 1),
                ME.has(Zone::Hand, BEARS, 1),
                ME.has_cards(Zone::Library, 1),
                ME.has(Zone::Exile, ULTIMATUM, 1),
            ]),
    ];

/// "Add {U}, {R}, or {W}": three colors are offered, and the mana alone pays for a
/// noncreature spell.
const ONE_OF_THREE_COLORS: &[Scenario] = &[Scenario::new(
    "Narset of the Ancient Way's mana is one of three colors for noncreature spells",
)
.interaction(&[SHOCK, STINGER])
.battlefield(P0, &[NARSET])
.hand(P0, &[SHOCK, STINGER])
.actions(&[
    ME.activates(NARSET, 0),
    Resolve,
    ME.deciding(DecisionKind::ChooseObject, 3),
    ME.chooses_color(Colors::RED),
    ME.life(22),
    ME.casts(SHOCK),
    ME.targets_player(THEM),
    Resolve,
    THEM.life(18),
    ME.has(Zone::Hand, STINGER, 1),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FLARE, CARDS_WITH_CYCLING),
    (MOLOCH, EXILED_TO_PLAY),
    (SYMBIOTE, SPELLS_WITH_MUTATE),
    (VENTURER, ODD_OR_EVEN),
    (ULTIMATUM, THE_REST_TO_HAND),
    (NARSET, ONE_OF_THREE_COLORS),
];
