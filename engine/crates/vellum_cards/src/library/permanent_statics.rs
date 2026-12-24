//! Static abilities and permissions that read more than a permanent's own characteristics
//! ([CR 604.2]): "Static abilities create continuous effects, some of which are prevention
//! effects or replacement effects." Doubled counters, the card types among cards exiled with a
//! permanent, a base toughness alone, a count of the other permanents and a least mana value
//! for the spells cast from the top of a library.
//!
//! [CR 604.2]: https://yawgatog.com/resources/magic-rules/#R6042

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, Assertion, ME, Permanent, Resolve, THEM, advance_to};

use crate::names;

const TALENT: &str = names::INNKEEPERS_TALENT;
const CURATOR: &str = names::KEEN_EYED_CURATOR;
const MAHA: &str = names::MAHA_ITS_FEATHERS_NIGHT;
const MARSHSTALKER: &str = names::PERSISTENT_MARSHSTALKER;
const GLARB: &str = names::GLARB_CALAMITYS_AUGUR;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const ELF: &str = names::GLISTENER_ELF;

/// Innkeeper's Talent: the ward of level 2, and the doubling of level 3 for counters on a
/// permanent and on a player.
const INNKEEPER: &[Scenario] = &[
    Scenario::new("Innkeeper's Talent gives a creature with a counter ward at level 2")
        .interaction(&[BOLT])
        .battlefield(P0, &[TALENT, names::FOREST])
        .permanents(
            P0,
            &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 1)],
        )
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.activates(TALENT, 1),
            Resolve,
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            ME.controls(BEARS, 1),
            THEM.has(Zone::Graveyard, BOLT, 1),
        ]),
    Scenario::new("Innkeeper's Talent doubles counters on a creature and poison at level 3")
        .interaction(&[ELF])
        .battlefield(
            P0,
            &[
                TALENT,
                BEARS,
                ELF,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
                names::FOREST,
            ],
        )
        .actions(&[
            ME.activates(TALENT, 1),
            Resolve,
            ME.activates(TALENT, 3),
            Resolve,
            ME.passes(),
            ME.targets(BEARS),
            Resolve,
            ME.counters(BEARS, CounterKind::PlusOne, 2),
            ME.passes(),
            ME.attacks_with(ELF),
            ME.done_attacking(),
            advance_to(1, TurnStep::End),
            THEM.player_counters(CounterKind::Poison, 2),
        ]),
];

/// "As long as there are four or more card types among cards exiled with this creature": three
/// are not enough.
const CURATED: &[Scenario] =
    &[
        Scenario::new("Keen-Eyed Curator grows with the fourth card type it exiles")
            .battlefield(
                P0,
                &[
                    CURATOR,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                ],
            )
            .graveyard(
                P1,
                &[
                    BEARS,
                    names::FOREST,
                    names::COUNTERSPELL,
                    names::OUST,
                    names::ISLAND,
                ],
            )
            .actions(&[
                ME.activates(CURATOR, 1),
                ME.targets(BEARS),
                Resolve,
                ME.activates(CURATOR, 1),
                ME.targets(names::FOREST),
                Resolve,
                ME.activates(CURATOR, 1),
                ME.targets(names::COUNTERSPELL),
                Resolve,
                ME.pt(CURATOR, 3, 3),
                ME.activates(CURATOR, 1),
                ME.targets(names::OUST),
                Resolve,
                ME.pt(CURATOR, 7, 7),
            ]),
    ];

/// Maha's ward, and the base toughness of 1 for the opponents' creatures alone.
const FEATHERS: &[Scenario] = &[
    Scenario::new("Maha, Its Feathers Night sets the base toughness of opposing creatures")
        .battlefield(P0, &[MAHA, BEARS])
        .battlefield(P1, &[BEARS])
        .actions(&[THEM.pt(BEARS, 2, 1), ME.pt(BEARS, 2, 2)]),
    Scenario::new("Maha's ward counters a spell of a player with no card to discard")
        .interaction(&[names::MURDER])
        .battlefield(P0, &[MAHA])
        .battlefield(P1, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P1, &[names::MURDER])
        .actions(&[
            THEM.casts(names::MURDER),
            ME.controls(MAHA, 1),
            THEM.has(Zone::Graveyard, names::MURDER, 1),
        ]),
];

/// "+1/+0 for each other Rat you control", and the return from the graveyard.
const RATS: &[Scenario] = &[
    Scenario::new("Persistent Marshstalker counts your other Rats only")
        .battlefield(P0, &[MARSHSTALKER, MARSHSTALKER])
        .battlefield(P1, &[MARSHSTALKER])
        .actions(&[ME.pt(MARSHSTALKER, 4, 1), THEM.pt(MARSHSTALKER, 3, 1)]),
    Scenario::new("Persistent Marshstalker returns attacking with seven cards in the graveyard")
        .battlefield(
            P0,
            &[MARSHSTALKER, names::SWAMP, names::SWAMP, names::SWAMP],
        )
        .graveyard(
            P0,
            &[
                MARSHSTALKER,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MARSHSTALKER),
            advance_to(1, TurnStep::DeclareAttackers),
            Resolve,
            ME.yes(),
            ME.controls(MARSHSTALKER, 2),
            ME.has(Zone::Graveyard, MARSHSTALKER, 0),
        ]),
];

/// Glarb's lands and spells from the top of the library, and its surveil.
const AUGUR: &[Scenario] = &[
    Scenario::new("Glarb casts a spell with mana value 4 from the top of the library")
        .interaction(&[names::JUGGERNAUT])
        .battlefield(
            P0,
            &[
                GLARB,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .library(P0, &[names::JUGGERNAUT, names::FOREST])
        .actions(&[
            ME.casts(names::JUGGERNAUT),
            Resolve,
            ME.controls(names::JUGGERNAUT, 1),
        ]),
    Scenario::new("Glarb casts an X spell from the top only with mana value 4 or more")
        .interaction(&[names::BLAZE])
        .battlefield(
            P0,
            &[
                GLARB,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .library(P0, &[names::BLAZE, names::FOREST])
        .actions(&[
            ME.casts(names::BLAZE),
            ME.x(3),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Glarb casts no spell with mana value 2 from the top")
        .battlefield(P0, &[GLARB, names::FOREST, names::FOREST])
        .library(P0, &[BEARS, names::FOREST])
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Library,
            card: BEARS,
            available: false,
        })]),
    // Face down it is a spell with mana value 0, whatever the card's is.
    Scenario::new("Glarb casts no creature face down from the top")
        .interaction(&[names::BATTERING_CRAGHORN, names::SPECTRAL_SAILOR])
        .battlefield(P0, &[GLARB, names::ISLAND, names::ISLAND, names::ISLAND])
        .hand(P0, &[names::SPECTRAL_SAILOR])
        .library(P0, &[names::BATTERING_CRAGHORN, names::FOREST])
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Library,
            card: names::BATTERING_CRAGHORN,
            available: false,
        })]),
    Scenario::new("Glarb plays a land from the top of the library")
        .battlefield(P0, &[GLARB])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.plays(names::FOREST),
            ME.controls(names::FOREST, 1),
            ME.library_top(&[names::ISLAND]),
        ]),
    Scenario::new("Glarb surveils 2")
        .battlefield(P0, &[GLARB])
        .library(P0, &[names::FOREST, names::ISLAND])
        .actions(&[
            ME.activates(GLARB, 3),
            Resolve,
            ME.picks_up_to(names::FOREST),
            ME.done_picking(),
            ME.has(Zone::Graveyard, names::FOREST, 1),
            ME.library_top(&[names::ISLAND]),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (TALENT, INNKEEPER),
    (CURATOR, CURATED),
    (MAHA, FEATHERS),
    (MARSHSTALKER, RATS),
    (GLARB, AUGUR),
];
