//! Tokens and permanent spells that are copies with exceptions: what the exception adds to the
//! copy, whose token it is, and what becomes of a copied permanent spell.

use vellum_card::{Castings, CounterKind, FaceIx, Subtype};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ASTRAL: &str = names::ASTRAL_DRAGON;
const BRAMBLE: &str = names::BRAMBLE_SOVEREIGN;
const DUPLICATE: &str = names::DACKS_DUPLICATE;
const EVIL: &str = names::ENDLESS_EVIL;
const MIIRYM: &str = names::MIIRYM_SENTINEL_WYRM;
const NALFESHNEE: &str = names::NALFESHNEE;
const VILE: &str = names::IRENICUSS_VILE_DUPLICATION;

const SPAWN: &str = names::ABOLETH_SPAWN;
const GRIFFIN: &str = names::MISTHOLLOW_GRIFFIN;
const MURDER: &str = names::MURDER;
const PACIFISM: &str = names::PACIFISM;
const RING: &str = names::SOL_RING;
const BEARS: &str = props::GREEN_CREATURE.card;
const BOLT: &str = names::DEMON_BOLT;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;

const RIGHT: Player = Player(P2);

/// "Create two tokens that are copies of target noncreature permanent, except they're 3/3 Dragon
/// creatures in addition to their other types, and they have flying."
const PROJECTED: &[Scenario] = &[
    Scenario::new("Copies of an opponent's artifact are 3/3 Dragons that keep its ability")
        .interaction(&[RING])
        .battlefield(P0, &[ISLAND; 8])
        .battlefield(P1, &[RING])
        .hand(P0, &[ASTRAL])
        .actions(&[
            ME.casts(ASTRAL),
            Resolve,
            ME.targets(RING),
            Resolve,
            ME.controls(RING, 2),
            ME.token_pt(RING, 3, 3),
            ME.creature(RING, true),
            ME.has_subtype(RING, Subtype::Dragon, true),
            THEM.controls(RING, 1),
            THEM.creature(RING, false),
        ]),
    // An Aura that is also a creature can't be attached to anything, so its token can't enter.
    Scenario::new("No token is made of an Aura that would be a creature")
        .interaction(&[PACIFISM])
        .battlefield(
            P0,
            &[
                BEARS,
                names::PLAINS,
                names::PLAINS,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
            ],
        )
        .hand(P0, &[ASTRAL, PACIFISM])
        .actions(&[
            ME.casts(PACIFISM),
            Resolve,
            ME.casts(ASTRAL),
            Resolve,
            ME.targets(PACIFISM),
            Resolve,
            ME.controls(PACIFISM, 1),
        ]),
];

/// "Whenever another nontoken creature enters, you may pay {1}{G}. If you do, that creature's
/// controller creates a token that's a copy of that creature."
const PAID_FOR: &[Scenario] = &[
    Scenario::new("The controller of the creature gets the token another player pays for")
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[BRAMBLE, FOREST, FOREST])
        .hand(P0, &[BEARS, ISLAND])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            stack(1),
            Resolve,
            THEM.yes(),
            stack(0),
            ME.controls(BEARS, 2),
            THEM.controls(BEARS, 0),
            THEM.tapped(FOREST, 2),
        ]),
    Scenario::new("Of three players, one pays, one gets the token and one has no part in it")
        .seats(3)
        .library(P0, &[ISLAND; 9])
        .library(P1, &[ISLAND; 9])
        .library(P2, &[ISLAND; 9])
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[FOREST, FOREST])
        .battlefield(P2, &[BRAMBLE, FOREST, FOREST])
        .hand(P0, &[BEARS, ISLAND])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            Resolve,
            RIGHT.yes(),
            ME.controls(BEARS, 2),
            THEM.controls(BEARS, 0),
            RIGHT.controls(BEARS, 0),
            RIGHT.tapped(FOREST, 2),
        ]),
    Scenario::new("A creature that has left is copied as it last was")
        .interaction(&[MURDER])
        .battlefield(P0, &[FOREST, FOREST, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[BRAMBLE, FOREST, FOREST])
        .hand(P0, &[BEARS, MURDER])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            ME.casts(MURDER),
            ME.targets(BEARS),
            Resolve,
            ME.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            THEM.yes(),
            ME.controls(BEARS, 1),
        ]),
];

/// "You may have this creature enter as a copy of any creature on the battlefield, except it has
/// haste and dethrone."
const DETHRONES: &[Scenario] =
    &[
        Scenario::new("A copy that attacks a player tied for the most life gets a counter")
            .battlefield(P0, &[ISLAND, ISLAND, MOUNTAIN, MOUNTAIN])
            .battlefield(P1, &[BEARS])
            .hand(P0, &[DUPLICATE])
            .actions(&[
                ME.casts(DUPLICATE),
                Resolve,
                ME.picks_up_to(BEARS),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                stack(1),
                Resolve,
                ME.counters(BEARS, CounterKind::PlusOne, 1),
            ]),
    ];

/// "Create a token that's a copy of enchanted creature, except the token is 1/1. When enchanted
/// creature dies, if that creature was a Horror, return this card to its owner's hand."
const HORRORS: &[Scenario] = &[
    Scenario::new("The Aura returns when its Horror dies")
        .interaction(&[SPAWN, MURDER])
        .battlefield(P0, &[SPAWN, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[EVIL, MURDER])
        .actions(&[
            ME.casts(EVIL),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            stack(1),
            Resolve,
            ME.has(Zone::Hand, EVIL, 1),
        ]),
    Scenario::new("The Aura stays in the graveyard when another creature dies")
        .interaction(&[MURDER])
        .battlefield(P0, &[BEARS, ISLAND, ISLAND, ISLAND, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[EVIL, MURDER])
        .actions(&[
            ME.casts(EVIL),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, EVIL, 1),
        ]),
    Scenario::new("The token of the enchanted creature is 1/1")
        .battlefield(P0, &[BEARS, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[EVIL])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(EVIL),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.controls(BEARS, 2),
            ME.token_pt(BEARS, 1, 1),
            ME.pt(BEARS, 2, 2),
        ]),
];

/// "Create a token that's a copy of target creature you control, except the token has flying and it
/// isn't legendary."
const NONLEGENDARY: &[Scenario] =
    &[
        Scenario::new("The copy of a legendary creature stays beside it")
            .interaction(&[MIIRYM])
            .battlefield(P0, &[MIIRYM, ISLAND, ISLAND, ISLAND, ISLAND])
            .hand(P0, &[VILE])
            .actions(&[ME.casts(VILE), Resolve, ME.controls(MIIRYM, 2)]),
    ];

/// "Whenever another nontoken Dragon you control enters, create a token that's a copy of it, except
/// the token isn't legendary."
const DRAGONS: &[Scenario] =
    &[
        Scenario::new("A Dragon you cast is copied, and its token is not copied again")
            .interaction(&[names::SHIVAN_DRAGON])
            .battlefield(
                P0,
                &[
                    MIIRYM, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                ],
            )
            .hand(P0, &[names::SHIVAN_DRAGON])
            .actions(&[
                ME.casts(names::SHIVAN_DRAGON),
                Resolve,
                stack(1),
                Resolve,
                stack(0),
                ME.controls(names::SHIVAN_DRAGON, 2),
            ]),
    ];

/// "Whenever you cast a spell from exile, copy it. ... If it's a permanent spell, the copy gains
/// haste and 'At the beginning of the end step, sacrifice this permanent.'"
const CAST_FROM_EXILE: &[Scenario] = &[
    Scenario::new("The token of a creature spell cast from exile attacks and is sacrificed")
        .interaction(&[GRIFFIN])
        .battlefield(P0, &[NALFESHNEE, ISLAND, ISLAND, ISLAND, ISLAND])
        .exile(P0, &[GRIFFIN])
        .library(P1, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(GRIFFIN),
            stack(2),
            Resolve,
            stack(2),
            Resolve,
            ME.controls(GRIFFIN, 1),
            Resolve,
            ME.controls(GRIFFIN, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GRIFFIN),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            advance_to(2, TurnStep::PrecombatMain),
            ME.controls(GRIFFIN, 1),
            ME.controls(NALFESHNEE, 1),
        ]),
    // Demon Bolt is foretold for {2} and cast from exile for {R}.
    Scenario::new("The copy of an instant cast from exile gets a target of its own")
        .interaction(&[BOLT])
        .battlefield(P0, &[NALFESHNEE, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BEARS, names::HILL_GIANT])
        .hand(P0, &[BOLT])
        .library(P0, &[ISLAND; 9])
        .library(P1, &[ISLAND; 9])
        .actions(&[
            ME.activates(BOLT, 1),
            ME.has(Zone::Exile, BOLT, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            Action::Cast {
                player: P0,
                card: BOLT,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(BEARS),
            stack(2),
            Resolve,
            ME.targets(names::HILL_GIANT),
            stack(2),
            Resolve,
            THEM.has(Zone::Graveyard, names::HILL_GIANT, 1),
            THEM.controls(BEARS, 1),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ASTRAL, PROJECTED),
    (BRAMBLE, PAID_FOR),
    (DUPLICATE, DETHRONES),
    (EVIL, HORRORS),
    (VILE, NONLEGENDARY),
    (MIIRYM, DRAGONS),
    (NALFESHNEE, CAST_FROM_EXILE),
];
