//! Targets in the target player's graveyard, an amount divided as announced, damage dealt to a
//! player at any point of a resolution, tokens attacking one opponent and searches that put
//! cards where the card says.

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const RITE: &str = names::RITE_OF_RENEWAL;
const URENI: &str = names::URENI_THE_SONG_UNENDING;
const SHRIEKER: &str = names::SONIC_SHRIEKER;
const SIEGEBREAKER: &str = names::MARDU_SIEGEBREAKER;
const HELLKITE: &str = names::MAGMATIC_HELLKITE;
const DANCERS: &str = names::LOTUSLIGHT_DANCERS;
const COP: &str = names::CIRCLE_OF_PROTECTION_RED;

const ELK: &str = props::VANILLA.card;
const BEAR: &str = props::GREEN_CREATURE.card;
const SPIRIT: &str = props::FLIER.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;

/// "Target player shuffles up to four target cards from their graveyard into their library":
/// only that player's cards can be chosen, after the player is.
pub const THEIR_GRAVEYARD: &[Scenario] =
    &[
        Scenario::new(
            "Rite of Renewal returns my card and shuffles only the target player's cards",
        )
        .battlefield(
            P0,
            &[names::FOREST, names::FOREST, names::FOREST, names::FOREST],
        )
        .hand(P0, &[RITE])
        .graveyard(P0, &[ELK, WOLF])
        .graveyard(P1, &[BEAR, SPIRIT])
        .actions(&[
            ME.casts(RITE),
            ME.target_count(1),
            ME.targets(ELK),
            ME.targets_player(THEM),
            // None, one or both cards in their graveyard: mine are not offered.
            ME.deciding(DecisionKind::TargetCount, 3),
            ME.target_count(1),
            ME.targets(BEAR),
            Resolve,
            ME.has(Zone::Hand, ELK, 1),
            ME.has(Zone::Graveyard, WOLF, 1),
            THEM.has(Zone::Library, BEAR, 1),
            ME.has(Zone::Exile, RITE, 1),
            THEM.has(Zone::Graveyard, SPIRIT, 1),
        ]),
    ];

/// "It deals X damage divided as you choose ... where X is the number of lands you control":
/// the division stays as announced when a land is destroyed with the trigger on the stack.
pub const DIVIDED_AS_ANNOUNCED: &[Scenario] =
    &[
        Scenario::new("Ureni's division stays as announced after a land is destroyed")
            .interaction(&[names::STRIP_MINE])
            .battlefield(
                P0,
                &[
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::FOREST,
                    names::ISLAND,
                    names::MOUNTAIN,
                ],
            )
            .hand(P0, &[URENI])
            .battlefield(P1, &[BEAR, WOLF, names::STRIP_MINE])
            .actions(&[
                ME.casts(URENI),
                Resolve,
                ME.target_count(2),
                ME.targets(BEAR),
                ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 5 }),
                THEM.activates(names::STRIP_MINE, 1),
                THEM.targets(names::MOUNTAIN),
                Resolve,
                ME.has(Zone::Graveyard, names::MOUNTAIN, 1),
                THEM.has(Zone::Graveyard, BEAR, 1),
                THEM.has(Zone::Graveyard, WOLF, 1),
            ]),
    ];

/// "If a player is dealt damage this way, they discard a card", read after the life gain.
pub const PLAYER_DEALT_DAMAGE: &[Scenario] = &[
    Scenario::new("Sonic Shrieker's damage to a player makes them discard")
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::PLAINS,
                names::SWAMP,
                names::MOUNTAIN,
                names::PLAINS,
            ],
        )
        .hand(P0, &[SHRIEKER])
        .hand(P1, &[ELK])
        .actions(&[
            ME.casts(SHRIEKER),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.life(22),
            THEM.has(Zone::Graveyard, ELK, 1),
        ]),
    Scenario::new("Sonic Shrieker's damage to a creature makes nobody discard")
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::PLAINS,
                names::SWAMP,
                names::MOUNTAIN,
                names::PLAINS,
            ],
        )
        .hand(P0, &[SHRIEKER])
        .battlefield(P1, &[BEAR])
        .hand(P1, &[ELK])
        .actions(&[
            ME.casts(SHRIEKER),
            Resolve,
            ME.targets(BEAR),
            Resolve,
            THEM.has(Zone::Graveyard, BEAR, 1),
            ME.life(22),
            THEM.has(Zone::Hand, ELK, 1),
        ]),
    Scenario::new("Sonic Shrieker's prevented damage makes nobody discard")
        .interaction(&[COP])
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::PLAINS,
                names::SWAMP,
                names::MOUNTAIN,
                names::PLAINS,
            ],
        )
        .hand(P0, &[SHRIEKER])
        .battlefield(P1, &[COP, names::PLAINS])
        .hand(P1, &[ELK])
        .actions(&[
            ME.casts(SHRIEKER),
            Resolve,
            ME.targets_player(THEM),
            THEM.activates(COP, 0),
            Resolve,
            THEM.life(20),
            ME.life(22),
            THEM.has(Zone::Hand, ELK, 1),
        ]),
];

/// "Create a tapped token that's a copy of the exiled card attacking that opponent": it attacks
/// the player, so their planeswalker is not asked about, and it is sacrificed at the next end
/// step.
pub const ATTACKING_THAT_OPPONENT: &[Scenario] =
    &[
        Scenario::new(
            "Mardu Siegebreaker's copy attacks the opponent and never their planeswalker",
        )
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::PLAINS,
                names::SWAMP,
                names::MOUNTAIN,
                ELK,
            ],
        )
        .hand(P0, &[SIEGEBREAKER])
        .battlefield(P1, &[WALKER])
        .actions(&[
            ME.casts(SIEGEBREAKER),
            Resolve,
            ME.target_count(1),
            Resolve,
            ME.has(Zone::Exile, ELK, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SIEGEBREAKER),
            ME.answers(DecisionKind::AttackTarget, Pick::DefendingPlayer),
            Resolve,
            ME.controls(ELK, 1),
            ME.attacking(ELK, 1),
            ME.tapped(ELK, 1),
            advance_to(1, TurnStep::EndOfCombat),
            // Siegebreaker's 4 and the Sambar copy's 2.
            THEM.life(14),
            THEM.has_loyalty(WALKER, 3),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(ELK, 0),
            ME.has(Zone::Exile, ELK, 1),
        ]),
    ];

/// "Puts it onto the battlefield tapped with a stun counter on it".
pub const ARRIVING_STUNNED: &[Scenario] =
    &[
        Scenario::new("Magmatic Hellkite's found land enters tapped with a stun counter")
            .battlefield(
                P0,
                &[
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                    names::MOUNTAIN,
                ],
            )
            // The second card keeps the game at this turn once the search is done.
            .hand(P0, &[HELLKITE, names::MOUNTAIN])
            .battlefield(P1, &[names::TUNDRA])
            .library(P1, &[names::ISLAND, names::PLAINS])
            .actions(&[
                ME.casts(HELLKITE),
                Resolve,
                Resolve,
                THEM.picks_up_to(names::PLAINS),
                THEM.has(Zone::Graveyard, names::TUNDRA, 1),
                THEM.controls(names::PLAINS, 1),
                THEM.counters(names::PLAINS, CounterKind::Stun, 1),
                THEM.tapped(names::PLAINS, 1),
            ]),
    ];

/// "A black card, a green card, and a blue card", one search and one card for each.
pub const ONE_OF_EACH: &[Scenario] =
    &[
        Scenario::new("Lotuslight Dancers finds one card of each color")
            .interaction(&[names::DARK_RITUAL, names::GIANT_GROWTH])
            .battlefield(
                P0,
                &[
                    names::SWAMP,
                    names::FOREST,
                    names::ISLAND,
                    names::FOREST,
                    names::FOREST,
                ],
            )
            .hand(P0, &[DANCERS])
            .library(
                P0,
                &[
                    names::DARK_RITUAL,
                    names::GIANT_GROWTH,
                    names::COUNTERSPELL,
                    names::FOREST,
                ],
            )
            .actions(&[
                ME.casts(DANCERS),
                Resolve,
                Resolve,
                ME.picks_up_to(names::GIANT_GROWTH),
                // Done, the black card and the blue one.
                ME.deciding(DecisionKind::ChooseUpTo, 3),
                ME.picks_up_to(names::DARK_RITUAL),
                ME.picks_up_to(names::COUNTERSPELL),
                ME.has(Zone::Graveyard, names::GIANT_GROWTH, 1),
                ME.has(Zone::Graveyard, names::DARK_RITUAL, 1),
                ME.has(Zone::Graveyard, names::COUNTERSPELL, 1),
                ME.has(Zone::Library, names::FOREST, 1),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RITE, THEIR_GRAVEYARD),
    (URENI, DIVIDED_AS_ANNOUNCED),
    (SHRIEKER, PLAYER_DEALT_DAMAGE),
    (SIEGEBREAKER, ATTACKING_THAT_OPPONENT),
    (HELLKITE, ARRIVING_STUNNED),
    (DANCERS, ONE_OF_EACH),
];
