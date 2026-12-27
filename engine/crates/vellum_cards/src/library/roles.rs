//! Role tokens ([CR 303.7](https://yawgatog.com/resources/magic-rules/#R3037)).

use vellum_engine::card::FaceIx;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const RAGE: &str = names::MONSTROUS_RAGE;
const ANTICS: &str = names::ASININE_ANTICS;
const CALGAR: &str = names::MARNEUS_CALGAR;
const CURSED: &str = "Cursed";
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const STALKER: &str = names::INVISIBLE_STALKER;
const ISLAND: &str = names::ISLAND;
const MONSTER: &str = "Monster";
const VANILLA: &str = props::VANILLA.card;
const KNIGHT: &str = names::BESOTTED_KNIGHT;
const ROYAL: &str = "Royal";
const BOLT: &str = names::LIGHTNING_BOLT;
const NATURALIZE: &str = names::NATURALIZE;

/// A Role is created attached to the creature without targeting it, and a later Role of the same
/// player on that creature puts the earlier one into the graveyard, while another player's Role
/// stays ([CR 303.7a](https://yawgatog.com/resources/magic-rules/#R3037a)): "If a permanent has
/// more than one Role controlled by the same player attached to it, each of those Roles except
/// the one with the most recent timestamp is put into its owner's graveyard."
pub const SCENARIOS: &[Scenario] = &[
    Scenario::new("A second Role of the same player puts the first into the graveyard")
        .hand(P0, &[RAGE, RAGE])
        .battlefield(P0, &[VANILLA, names::MOUNTAIN, names::MOUNTAIN])
        .actions(&[
            ME.casts(RAGE),
            Resolve,
            // 2/1, +2/+0 until end of turn and +1/+1 from the Monster Role.
            ME.pt(VANILLA, 5, 2),
            ME.controls(MONSTER, 1),
            ME.casts(RAGE),
            Resolve,
            ME.pt(VANILLA, 7, 2),
            ME.controls(MONSTER, 1),
            ME.has_cards(Zone::Graveyard, 2),
        ]),
    // Player 1 answers player 0's Rage with their own, and both resolve.
    Scenario::new("Roles of two players on one creature both stay")
        .hand(P0, &[RAGE])
        .battlefield(P0, &[VANILLA, names::MOUNTAIN])
        .hand(P1, &[RAGE])
        .battlefield(P1, &[names::MOUNTAIN])
        .actions(&[
            ME.casts(RAGE),
            THEM.casts(RAGE),
            Resolve,
            ME.pt(VANILLA, 8, 3),
            ME.controls(MONSTER, 1),
            THEM.controls(MONSTER, 1),
        ]),
    // A creature with a Role, an Aura, and an Equipment attached to it at once.
    Scenario::new("A creature can hold a Role, an Aura, and an Equipment at once")
        .hand(P0, &[names::PACIFISM, RAGE])
        .battlefield(
            P0,
            &[
                VANILLA,
                names::BONESPLITTER,
                names::PLAINS,
                names::PLAINS,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .interaction(&[names::PACIFISM, names::BONESPLITTER])
        .actions(&[
            ME.activates(names::BONESPLITTER, 1),
            Resolve,
            ME.casts(names::PACIFISM),
            Resolve,
            ME.casts(RAGE),
            Resolve,
            ME.pt(VANILLA, 7, 2),
            ME.controls(MONSTER, 1),
            ME.controls(names::PACIFISM, 1),
            ME.controls(names::BONESPLITTER, 1),
            ME.passes(),
            advance_to(2, TurnStep::PrecombatMain),
        ]),
];

/// Two Roles a player creates on one creature at once, as Parallel Lives makes them: the player
/// keeps one, as Monstrous Rage's rulings say, and the other goes to the graveyard. The two are
/// identical, so the engine asks nothing.
pub const DOUBLED: &[Scenario] =
    &[
        Scenario::new("Of two Roles created at once on a creature, the player keeps one")
            .hand(P0, &[RAGE])
            .battlefield(P0, &[VANILLA, names::PARALLEL_LIVES, names::MOUNTAIN])
            .interaction(&[names::PARALLEL_LIVES])
            .actions(&[
                ME.casts(RAGE),
                Resolve,
                ME.pt(VANILLA, 5, 2),
                ME.controls(MONSTER, 1),
            ]),
    ];

/// Player 0 gives their 2/1 a Royal Role with Besotted Knight's Adventure, and player 1 holds
/// `spell` and the lands to cast it and pay for ward.
const fn royal(name: &'static str, spell: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .hand(P0, &[KNIGHT])
        .battlefield(P0, &[VANILLA, names::PLAINS])
        .hand(P1, spell)
        .battlefield(P1, &[names::MOUNTAIN, names::FOREST, names::FOREST])
}

/// A Royal Role gives its creature ward {1}
/// ([CR 111.10m](https://yawgatog.com/resources/magic-rules/#R11110m)): "Enchanted creature gets
/// +1/+1 and has ward {1}." The creature has the ward, not the Role.
pub const ROYAL_ROLES: &[Scenario] = &[
    royal("An unpaid ward of a Royal Role counters the spell", &[BOLT])
        .interaction(&[BOLT])
        .actions(&[
            ME.casts_face(KNIGHT, FaceIx::BACK),
            Resolve,
            ME.pt(VANILLA, 3, 2),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(VANILLA),
            Resolve,
            THEM.no(),
            stack(0),
            ME.controls(VANILLA, 1),
        ]),
    royal(
        "Paying the ward of a Royal Role lets the spell resolve",
        &[BOLT],
    )
    .interaction(&[BOLT])
    .actions(&[
        ME.casts_face(KNIGHT, FaceIx::BACK),
        Resolve,
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets(VANILLA),
        Resolve,
        THEM.yes(),
        Resolve,
        ME.controls(VANILLA, 0),
    ]),
    royal(
        "A spell that targets the Royal Role meets no ward",
        &[NATURALIZE],
    )
    .interaction(&[NATURALIZE])
    .actions(&[
        ME.casts_face(KNIGHT, FaceIx::BACK),
        Resolve,
        ME.passes(),
        THEM.casts(NATURALIZE),
        stack(0),
        ME.controls(ROYAL, 0),
        ME.pt(VANILLA, 2, 1),
    ]),
    // A Royal Role replaces the same player's Cursed Role on a creature: 3/3 -> 1/1 -> 4/4.
    Scenario::new("A Royal Role replaces a Cursed Role on the same creature")
        .hand(P0, &[ANTICS, names::CONTROL_MAGIC, KNIGHT])
        .battlefield(
            P0,
            &[
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                ISLAND,
                names::PLAINS,
            ],
        )
        .battlefield(P1, &[GIANT])
        .interaction(&[ANTICS, names::CONTROL_MAGIC])
        .actions(&[
            ME.casts(ANTICS),
            Resolve,
            ME.controls(CURSED, 1),
            THEM.pt(GIANT, 1, 1),
            ME.casts(names::CONTROL_MAGIC),
            Resolve,
            ME.pt(GIANT, 1, 1),
            ME.casts_face(KNIGHT, FaceIx::BACK),
            Resolve,
            ME.controls(CURSED, 0),
            ME.controls(ROYAL, 1),
            ME.pt(GIANT, 4, 4),
            ME.passes(),
            advance_to(1, TurnStep::End),
        ]),
];

/// "You may cast this spell as though it had flash if you pay {2} more to cast it"
/// ([CR 601.3c](https://yawgatog.com/resources/magic-rules/#R6013c)), and "for each creature your
/// opponents control": nothing is targeted, so a creature with hexproof gets a Role too
/// ([CR 702.11b](https://yawgatog.com/resources/magic-rules/#R70211b)).
pub const ON_EACH_CREATURE: &[Scenario] = &[
    Scenario::new("Asinine Antics costs {4} in the main phase and curses each creature of theirs")
        .hand(P0, &[ANTICS])
        .battlefield(
            P0,
            &[VANILLA, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .battlefield(P1, &[GIANT, BEARS])
        .actions(&[
            ME.casts(ANTICS),
            ME.tapped(ISLAND, 4),
            Resolve,
            ME.controls(CURSED, 2),
            THEM.pt(GIANT, 1, 1),
            THEM.pt(BEARS, 1, 1),
            ME.pt(VANILLA, 2, 1),
        ]),
    // Three players: "your opponents" is both of the others.
    Scenario::new("Asinine Antics curses the creatures of every opponent")
        .seats(3)
        .hand(P0, &[ANTICS])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[GIANT])
        .battlefield(P2, &[BEARS])
        .actions(&[
            ME.casts(ANTICS),
            Resolve,
            ME.controls(CURSED, 2),
            Player(P1).pt(GIANT, 1, 1),
            Player(P2).pt(BEARS, 1, 1),
        ]),
    // All the Roles enter in one event (CR 608.2f), so "whenever one or more tokens you control
    // enter, draw a card" triggers once for the three of them.
    Scenario::new("Asinine Antics curses three creatures in one event")
        .hand(P0, &[ANTICS])
        .battlefield(P0, &[CALGAR, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[GIANT, BEARS, VANILLA])
        .interaction(&[CALGAR])
        .actions(&[
            ME.casts(ANTICS),
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            ME.has_cards(Zone::Hand, 1),
            ME.controls(CURSED, 3),
            THEM.pt(GIANT, 1, 1),
            THEM.pt(BEARS, 1, 1),
            THEM.pt(VANILLA, 1, 1),
        ]),
    Scenario::new("Asinine Antics costs {2} more on the other player's turn")
        .at(2, P1, TurnStep::BeginningOfCombat)
        .hand(P0, &[ANTICS])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        // The other player can still act, so the turn doesn't move on before the end is compared.
        .hand(P1, &[BOLT])
        .battlefield(P1, &[STALKER, names::MOUNTAIN])
        .interaction(&[BOLT, STALKER])
        .actions(&[
            THEM.passes(),
            Action::Cast {
                player: P0,
                card: ANTICS,
                face: FaceIx::FRONT,
                costs: vellum_card::Castings::only(0),
            },
            Resolve,
            ME.tapped(ISLAND, 6),
            THEM.pt(STALKER, 1, 1),
        ]),
    Scenario::new("Asinine Antics replaces its caster's Role and leaves another player's")
        .hand(P0, &[RAGE, ANTICS])
        .battlefield(P0, &[names::MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[RAGE])
        .battlefield(P1, &[BEARS, names::MOUNTAIN])
        .interaction(&[RAGE])
        .actions(&[
            ME.casts(RAGE),
            THEM.casts(RAGE),
            Resolve,
            ME.controls(MONSTER, 1),
            THEM.controls(MONSTER, 1),
            ME.casts(ANTICS),
            Resolve,
            ME.controls(MONSTER, 0),
            THEM.controls(MONSTER, 1),
            ME.controls(CURSED, 1),
            // Base 1/1, +2/+0 from each Rage and +1/+1 from the other player's Monster Role.
            THEM.pt(BEARS, 6, 2),
        ]),
];

const TOKEN_KINDS: &[Scenario] =
    &[
        Scenario::new("Different tokens created together trigger one draw")
            .hand(P0, &[names::MASCOT_EXHIBITION])
            .battlefield(
                P0,
                &[
                    CALGAR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                ],
            )
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .interaction(&[CALGAR])
            .actions(&[
                ME.casts(names::MASCOT_EXHIBITION),
                Resolve,
                stack(1),
                Resolve,
                stack(0),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::MONSTROUS_RAGE, SCENARIOS),
    (names::MONSTROUS_RAGE, DOUBLED),
    (KNIGHT, ROYAL_ROLES),
    (ANTICS, ON_EACH_CREATURE),
    (names::MASCOT_EXHIBITION, TOKEN_KINDS),
];
