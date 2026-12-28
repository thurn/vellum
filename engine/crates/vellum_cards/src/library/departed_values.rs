//! What an ability reads of the object it triggered on once that object has left
//! ([CR 608.2h]): "if it's no longer in that zone ... the effect uses the object's last known
//! information."
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

mod counters;

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const RAKDOS: &str = names::RAKDOS_THE_MUSCLE;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;

/// The mana value of a sacrificed creature. The cards exiled may be played with mana of any type
/// until the player's next end step, which is this turn's.
pub const SACRIFICED_MANA_VALUE: &[Scenario] = &[
    Scenario::new("Rakdos exiles two cards for a sacrificed creature of mana value 2")
        .interaction(&[BOLT])
        .battlefield(P0, &[RAKDOS, BEARS, ISLAND])
        .library(P1, &[BOLT, MOUNTAIN, ISLAND, ISLAND])
        .actions(&[
            ME.activates(RAKDOS, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            THEM.has_cards(Zone::Exile, 2),
            Resolve,
            ME.tapped(RAKDOS, 1),
            ME.plays(MOUNTAIN),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.controls(MOUNTAIN, 1),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
    Scenario::new("Rakdos exiles nothing for a sacrificed creature of mana value 0")
        .battlefield(P0, &[RAKDOS, names::ORNITHOPTER])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(RAKDOS, 1),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.has_cards(Zone::Exile, 0),
            THEM.has_cards(Zone::Library, 3),
        ]),
];

const DUPLICATOR: &str = names::ESOTERIC_DUPLICATOR;
const RAVAGER: &str = names::ARCBOUND_RAVAGER;
const MASK: &str = names::MASK_OF_THE_JADECRAFTER;
const GOLEM: &str = "Golem Token";

/// A delayed ability copies a token that no longer exists. The size of an X/X token is one of
/// its copiable values ([CR 707.2](https://yawgatog.com/resources/magic-rules/#R7072)), so the
/// copy keeps it.
pub const SACRIFICED_SIZED_TOKEN: &[Scenario] =
    &[
        Scenario::new("Esoteric Duplicator copies a sacrificed 3/3 Golem token at its size")
            .interaction(&[RAVAGER, MASK])
            .battlefield(
                P0,
                &[DUPLICATOR, MASK, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
            )
            .permanents(
                P0,
                &[Permanent::new(RAVAGER)
                    .counters(CounterKind::PlusOne, 1)
                    .tapped()],
            )
            .actions(&[
                ME.activates(MASK, 0),
                ME.x(3),
                Resolve,
                ME.no(),
                Resolve,
                ME.token_pt(GOLEM, 3, 3),
                ME.activates(RAVAGER, 0),
                ME.picks(GOLEM),
                Resolve,
                ME.yes(),
                ME.controls(GOLEM, 0),
                Resolve,
                advance_to(1, TurnStep::End),
                stack(1),
                Resolve,
                ME.controls(GOLEM, 1),
                ME.token_pt(GOLEM, 3, 3),
            ]),
    ];

const ELEMENTAL: &str = names::ROTISSERIE_ELEMENTAL;
const TRIBUTE: &str = names::TRIBUTE_TO_HUNGER;
const GROWTH: &str = names::GIANT_GROWTH;

/// "Exile the top X cards of your library, where X is the number of skewer counters on this
/// creature", once the creature is a card in the graveyard with no counters (see CR 122.2).
pub const SACRIFICED_COUNTERS: &[Scenario] = &[
    Scenario::new("Rotisserie Elemental exiles a card for each counter it was sacrificed with")
        .permanents(
            P0,
            &[Permanent::new(ELEMENTAL).counters(CounterKind::Skewer, 2)],
        )
        .library(P0, &[MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.attacks_with(ELEMENTAL),
            advance_to(1, TurnStep::CombatDamage),
            THEM.life(19),
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, ELEMENTAL, 1),
            ME.has_cards(Zone::Exile, 3),
            ME.has_cards(Zone::Library, 2),
            advance_to(1, TurnStep::PostcombatMain),
            ME.plays(MOUNTAIN),
            ME.controls(MOUNTAIN, 1),
        ]),
    Scenario::new("Rotisserie Elemental kept gains a counter and exiles nothing")
        .permanents(
            P0,
            &[Permanent::new(ELEMENTAL).counters(CounterKind::Skewer, 2)],
        )
        .library(P0, &[ISLAND; 5])
        .actions(&[
            ME.attacks_with(ELEMENTAL),
            advance_to(1, TurnStep::CombatDamage),
            Resolve,
            ME.no(),
            ME.controls(ELEMENTAL, 1),
            ME.counters(ELEMENTAL, CounterKind::Skewer, 3),
            ME.has_cards(Zone::Exile, 0),
        ]),
];

/// "That creature's toughness" is what it was on the battlefield: Giant Growth makes the 2/2
/// a 5/5, and the card in the graveyard is a 2/2 again.
pub const SACRIFICED_TOUGHNESS: &[Scenario] =
    &[
        Scenario::new("Tribute to Hunger gains the toughness the creature had on the battlefield")
            .interaction(&[GROWTH])
            .battlefield(
                P0,
                &[names::SWAMP, names::SWAMP, names::SWAMP, names::FOREST],
            )
            .hand(P0, &[TRIBUTE, GROWTH])
            .battlefield(P1, &[BEARS])
            .actions(&[
                ME.casts(GROWTH),
                Resolve,
                THEM.pt(BEARS, 5, 5),
                ME.casts(TRIBUTE),
                Resolve,
                THEM.has(Zone::Graveyard, BEARS, 1),
                ME.life(25),
            ]),
    ];

const DRAGON: &str = names::ALABASTER_DRAGON;
const TRICKSTER: &str = names::COSIS_TRICKSTER;
const CRYPT: &str = names::TORMODS_CRYPT;
const MURDER: &str = names::MURDER;
const COUNTERPART: &str = names::CACKLING_COUNTERPART;

/// "Its owner shuffles it into their library" still shuffles once the card has left the
/// graveyard ([CR 701.24c](https://yawgatog.com/resources/magic-rules/#R70124c)): "that library
/// is shuffled even if none of those objects are in the zone they're expected to be in". Cosi's
/// Trickster sees the shuffle. A token has ceased to exist by the time the ability resolves, and
/// its owner's library is shuffled all the same.
pub const SHUFFLES_A_DEPARTED_CARD: &[Scenario] = &[
    Scenario::new("Alabaster Dragon exiled from the graveyard still has its owner shuffle")
        .interaction(&[TRICKSTER, CRYPT, MURDER])
        .battlefield(P0, &[DRAGON, CRYPT, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[TRICKSTER])
        .actions(&[
            ME.casts(MURDER),
            ME.targets(DRAGON),
            Resolve,
            stack(1),
            ME.activates(CRYPT, 0),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Exile, DRAGON, 1),
            Resolve,
            Resolve,
            THEM.yes(),
            THEM.pt(TRICKSTER, 2, 2),
            ME.has(Zone::Exile, DRAGON, 1),
        ]),
    Scenario::new("A token Alabaster Dragon has its owner shuffle after it ceases to exist")
        .interaction(&[TRICKSTER, COUNTERPART, MURDER])
        .battlefield(
            P0,
            &[
                DRAGON, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[COUNTERPART, MURDER, MURDER])
        .battlefield(P1, &[TRICKSTER])
        .actions(&[
            ME.casts(COUNTERPART),
            Resolve,
            ME.casts(MURDER),
            ME.targets(DRAGON),
            Resolve,
            Resolve,
            Resolve,
            THEM.yes(),
            THEM.pt(TRICKSTER, 2, 2),
            ME.casts(MURDER),
            ME.targets(DRAGON),
            Resolve,
            Resolve,
            Resolve,
            THEM.yes(),
            THEM.pt(TRICKSTER, 3, 3),
        ]),
    Scenario::new("A stolen Alabaster Dragon is shuffled by its owner, not its controller")
        .interaction(&[TRICKSTER, names::CONTROL_MAGIC, MURDER])
        .battlefield(
            P0,
            &[
                TRICKSTER, SWAMP, SWAMP, SWAMP, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[names::CONTROL_MAGIC, MURDER])
        .battlefield(P1, &[DRAGON])
        .actions(&[
            ME.casts(names::CONTROL_MAGIC),
            ME.targets(DRAGON),
            Resolve,
            ME.controls(DRAGON, 1),
            ME.casts(MURDER),
            ME.targets(DRAGON),
            Resolve,
            Resolve,
            Resolve,
            ME.yes(),
            ME.pt(TRICKSTER, 2, 2),
        ]),
];

const DREAD: &str = names::DREAD;

/// [`SHUFFLES_A_DEPARTED_CARD`] of "shuffle it into its owner's library", which names the source
/// itself.
pub const SHUFFLES_A_DEPARTED_SOURCE: &[Scenario] = &[
    Scenario::new("Dread exiled from the graveyard still has its owner shuffle")
        .interaction(&[TRICKSTER, CRYPT, MURDER])
        .battlefield(P0, &[DREAD, CRYPT, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[MURDER])
        .battlefield(P1, &[TRICKSTER])
        .actions(&[
            ME.casts(MURDER),
            ME.targets(DREAD),
            Resolve,
            stack(1),
            ME.activates(CRYPT, 0),
            ME.targets_player(ME),
            Resolve,
            ME.has(Zone::Exile, DREAD, 1),
            Resolve,
            Resolve,
            THEM.yes(),
            THEM.pt(TRICKSTER, 2, 2),
            ME.has(Zone::Exile, DREAD, 1),
        ]),
    Scenario::new("A token Dread has its owner shuffle after it ceases to exist")
        .interaction(&[TRICKSTER, COUNTERPART, MURDER])
        .battlefield(P0, &[DREAD, SWAMP, SWAMP, SWAMP, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[COUNTERPART, MURDER])
        .battlefield(P1, &[TRICKSTER])
        .actions(&[
            ME.casts(COUNTERPART),
            Resolve,
            ME.controls(DREAD, 2),
            ME.casts(MURDER),
            ME.targets(DREAD),
            Resolve,
            Resolve,
            Resolve,
            THEM.yes(),
            THEM.pt(TRICKSTER, 2, 2),
        ]),
];

const LEMBAS: &str = names::LEMBAS;

/// [`SHUFFLES_A_DEPARTED_CARD`] of a permanent that went to the graveyard to pay its own cost.
pub const SHUFFLES_A_DEPARTED_ARTIFACT: &[Scenario] =
    &[
        Scenario::new("Lembas exiled from the graveyard still has its owner shuffle")
            .interaction(&[TRICKSTER, CRYPT])
            .battlefield(P0, &[LEMBAS, CRYPT, SWAMP, SWAMP])
            .battlefield(P1, &[TRICKSTER])
            .actions(&[
                ME.activates(LEMBAS, 1),
                stack(2),
                ME.activates(CRYPT, 0),
                ME.targets_player(ME),
                Resolve,
                ME.has(Zone::Exile, LEMBAS, 1),
                Resolve,
                Resolve,
                THEM.yes(),
                THEM.pt(TRICKSTER, 2, 2),
                Resolve,
                ME.life(23),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RAKDOS, SACRIFICED_MANA_VALUE),
    (DUPLICATOR, SACRIFICED_SIZED_TOKEN),
    (ELEMENTAL, SACRIFICED_COUNTERS),
    (TRIBUTE, SACRIFICED_TOUGHNESS),
    (DRAGON, SHUFFLES_A_DEPARTED_CARD),
    (DREAD, SHUFFLES_A_DEPARTED_SOURCE),
    (LEMBAS, SHUFFLES_A_DEPARTED_ARTIFACT),
    (counters::GOAT, counters::TAKEN_AND_KILLED),
    (counters::COVENANT, counters::RETURNED),
    (counters::URCHIN, counters::EXILED),
    (counters::REAPER, counters::TAKEN),
];
