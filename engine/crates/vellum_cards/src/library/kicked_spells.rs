//! What kicked spells cost, "The first kicked spell you cast each turn costs {1} less to cast."
//! ([`vellum_card::RuleChange::nth_spell_costs`] with [`vellum_card::Filter::WasKicked`]), and cards
//! with a kicker ability ([`vellum_card::Filter::HasKicker`]).

use vellum_card::Castings;
use vellum_engine::ids::Seat;
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const GECKO: &str = names::VINE_GECKO;
const SPROUTLING: &str = names::MURASA_SPROUTLING;
const CHRONICLER: &str = names::CORALHELM_CHRONICLER;
/// {1}{U}, kicker {1}{U}.
const ROIL: &str = names::INTO_THE_ROIL;
/// {R}, kicker {R}.
const BUSHWHACKER: &str = names::GOBLIN_BUSHWHACKER;
/// {R}, kicker {4}.
const LIGHTNING: &str = names::BURST_LIGHTNING;
/// {0}, multikicker {2}.
const CHALICE: &str = names::EVERFLOWING_CHALICE;
/// {2}{U}, multikicker {1}{U}.
const ELITE: &str = names::ENCLAVE_ELITE;
const SHIKO: &str = names::SHIKO_PARAGON_OF_THE_WAY;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const TWINCAST: &str = names::TWINCAST;
const UNSUMMON: &str = names::UNSUMMON;
const GROWTH: &str = names::BATTLEGROWTH;
const BEARS: &str = props::GREEN_CREATURE.card;
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;

/// `player` casts `card` with its kicker cost paid.
const fn kicks(player: Seat, card: &'static str) -> Action {
    Action::Cast {
        player,
        card,
        face: vellum_card::FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

/// `ME` pays a multikicker cost `n` times.
const fn times(n: u64) -> Action {
    ME.answers(DecisionKind::Mode, Pick::Number { n })
}

/// Murasa Sproutling costs {3}{G}{G} kicked.
///
/// The kicker is announced ([CR 601.2b]) before the total cost is determined ([CR 601.2f]): "The
/// total cost is the mana cost or alternative cost (as determined in rule 601.2b), plus all
/// additional costs and cost increases, and minus all cost reductions." A spell counts as the
/// first once it becomes cast ([CR 601.2i]).
///
/// [CR 601.2b]: https://yawgatog.com/resources/magic-rules/#R6012b
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
/// [CR 601.2i]: https://yawgatog.com/resources/magic-rules/#R6012i
const DISCOUNT: &[Scenario] = &[
    Scenario::new("only the first kicked spell of a turn costs less, and each adds a counter")
        .interaction(&[SPROUTLING])
        .battlefield(
            P0,
            &[
                GECKO, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .hand(P0, &[SPROUTLING, SPROUTLING])
        .actions(&[
            kicks(P0, SPROUTLING),
            ME.tapped(FOREST, 4),
            Resolve,
            ME.pt(GECKO, 3, 3),
            Resolve,
            kicks(P0, SPROUTLING),
            ME.tapped(FOREST, 9),
            Resolve,
            ME.pt(GECKO, 4, 4),
        ]),
    Scenario::new("a spell that isn't kicked costs as much as ever and is not the first")
        .interaction(&[SPROUTLING])
        .battlefield(
            P0,
            &[
                GECKO, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .hand(P0, &[SPROUTLING, SPROUTLING])
        .actions(&[
            ME.casts(SPROUTLING),
            ME.tapped(FOREST, 3),
            stack(1),
            Resolve,
            kicks(P0, SPROUTLING),
            ME.tapped(FOREST, 7),
            Resolve,
            ME.pt(GECKO, 3, 3),
        ]),
    Scenario::new("the first kicked spell of the opponent's turn costs less too")
        .interaction(&[ROIL])
        .battlefield(P0, &[GECKO, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[BEARS, WOLF])
        .hand(P0, &[ROIL, ROIL])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            kicks(P0, ROIL),
            ME.targets(BEARS),
            ME.tapped(ISLAND, 3),
            Resolve,
            Resolve,
            THEM.has(Zone::Hand, BEARS, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            kicks(P0, ROIL),
            ME.targets(WOLF),
            ME.tapped(ISLAND, 6),
        ]),
    // Goblin Bushwhacker costs {R}{R} kicked.
    Scenario::new(
        "a first kicked spell with no generic mana to take off is the first all the same",
    )
    .interaction(&[BUSHWHACKER, SPROUTLING])
    .battlefield(
        P0,
        &[
            GECKO, MOUNTAIN, MOUNTAIN, FOREST, FOREST, FOREST, FOREST, FOREST,
        ],
    )
    .hand(P0, &[BUSHWHACKER, SPROUTLING])
    .actions(&[
        kicks(P0, BUSHWHACKER),
        ME.tapped(MOUNTAIN, 2),
        Resolve,
        Resolve,
        Resolve,
        kicks(P0, SPROUTLING),
        ME.tapped(FOREST, 5),
    ]),
    Scenario::new("a kicked spell cast before Vine Gecko arrived was the first")
        .interaction(&[SPROUTLING])
        .battlefield(P0, &[FOREST; 12])
        .hand(P0, &[SPROUTLING, GECKO, SPROUTLING])
        .actions(&[
            kicks(P0, SPROUTLING),
            ME.tapped(FOREST, 5),
            Resolve,
            ME.casts(GECKO),
            Resolve,
            kicks(P0, SPROUTLING),
            ME.tapped(FOREST, 12),
        ]),
    Scenario::new("a kicked spell that is countered was the first")
        .interaction(&[SPROUTLING])
        .battlefield(
            P0,
            &[
                GECKO, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST,
            ],
        )
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P0, &[SPROUTLING, SPROUTLING])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            kicks(P0, SPROUTLING),
            ME.tapped(FOREST, 4),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, SPROUTLING, 1),
            kicks(P0, SPROUTLING),
            ME.tapped(FOREST, 9),
        ]),
    // A copy of a spell is put onto the stack without being cast (see CR 707.10).
    Scenario::new("neither an opponent's kicked spell nor your copy of it is your first")
        .interaction(&[LIGHTNING, TWINCAST, ROIL, UNSUMMON])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[GECKO, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(
            P1,
            &[BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        // Unsummon and the sixth Island give the player something to do after each cast.
        .hand(P0, &[TWINCAST, ROIL, UNSUMMON])
        .hand(P1, &[LIGHTNING])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            kicks(P1, LIGHTNING),
            THEM.targets_player(ME),
            THEM.tapped(MOUNTAIN, 5),
            ME.casts(TWINCAST),
            Resolve,
            ME.targets_player(THEM),
            stack(2),
            ME.pt(GECKO, 2, 2),
            kicks(P0, ROIL),
            ME.targets(BEARS),
            ME.tapped(ISLAND, 5),
        ]),
    // Into the Roil's copy costs only its kicker {1}{U}, less {1}. That copy of a card is cast (see
    // CR 707.12), so the next kicked spell costs the whole {2}{U}{U}.
    Scenario::new("a kicked copy of a card that is cast is the first")
        .interaction(&[SHIKO, ROIL])
        .battlefield(
            P0,
            &[
                GECKO,
                names::PLAINS,
                MOUNTAIN,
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
        .battlefield(P1, &[BEARS, WOLF])
        .hand(P0, &[SHIKO, ROIL])
        .graveyard(P0, &[ROIL])
        .library(P0, &[ISLAND; 4])
        .actions(&[
            ME.casts(SHIKO),
            Resolve,
            Resolve,
            ME.answers(
                DecisionKind::CastOffer,
                Pick::Cast {
                    card: ROIL,
                    face: vellum_card::FaceIx::FRONT,
                    costs: Castings::only(0),
                },
            ),
            ME.targets(BEARS),
            ME.tapped(ISLAND, 4),
            Resolve,
            Resolve,
            kicks(P0, ROIL),
            ME.targets(WOLF),
            ME.tapped(ISLAND, 8),
        ]),
];

/// A multikicker cost is a kicker cost ([CR 702.33c]), and however often it is paid the spell is one
/// kicked spell.
///
/// [CR 702.33c]: https://yawgatog.com/resources/magic-rules/#R70233c
const MULTIKICKED: &[Scenario] = &[
    Scenario::new("a spell with multikicker costs {1} less if it is kicked at all")
        .interaction(&[CHALICE])
        .battlefield(P0, &[GECKO, FOREST, FOREST, FOREST, FOREST, FOREST])
        .hand(P0, &[CHALICE, CHALICE])
        .actions(&[
            ME.casts(CHALICE),
            // None to three: the third payment is the last that five Forests make.
            ME.deciding(DecisionKind::Mode, 4),
            times(2),
            ME.tapped(FOREST, 3),
            Resolve,
            ME.pt(GECKO, 3, 3),
            Resolve,
            ME.counters(CHALICE, CounterKind::Charge, 2),
            ME.casts(CHALICE),
            // The first Chalice pays {2} of {4}.
            times(2),
            ME.tapped(FOREST, 5),
        ]),
    // {3}{U}{U} less {3} is {U}{U}, where {2}{U} takes three lands.
    Scenario::new("a spell with multikicker that only its kicked cost makes payable is kicked")
        .interaction(&[ELITE])
        .battlefield(P0, &[GECKO, GECKO, GECKO, ISLAND, ISLAND])
        .hand(P0, &[ELITE])
        .actions(&[
            ME.casts(ELITE),
            ME.tapped(ISLAND, 2),
            Resolve,
            Resolve,
            Resolve,
            Resolve,
            ME.pt(ELITE, 3, 3),
        ]),
    Scenario::new("a spell with multikicker is not offered where neither cost is payable")
        .interaction(&[ELITE, UNSUMMON])
        .battlefield(P0, &[GECKO, GECKO, ISLAND, ISLAND])
        .hand(P0, &[ELITE, UNSUMMON])
        // Pass, or cast Unsummon.
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

const REVEALED: &[Scenario] = &[
    // Vine Gecko only mentions kicked spells, and Into the Roil is the sixth card.
    Scenario::new("a card with kicker or multikicker among the top five may be revealed")
        .interaction(&[SPROUTLING, CHALICE, GECKO, ROIL])
        .battlefield(P0, &[ISLAND; 3])
        .hand(P0, &[CHRONICLER])
        .library(P0, &[SPROUTLING, BEARS, CHALICE, GECKO, FOREST, ROIL])
        .actions(&[
            ME.casts(CHRONICLER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(CHALICE),
            ME.has(Zone::Hand, CHALICE, 1),
            ME.has_cards(Zone::Hand, 1),
            ME.has_cards(Zone::Library, 5),
            ME.library_top(&[ROIL]),
        ]),
    Scenario::new("a kicked spell draws a card, then discards one")
        .interaction(&[SPROUTLING, GROWTH])
        .battlefield(
            P0,
            &[CHRONICLER, FOREST, FOREST, FOREST, FOREST, FOREST, FOREST],
        )
        // Battlegrowth and the sixth Forest keep the game from moving on.
        .hand(P0, &[SPROUTLING, BEARS, GROWTH])
        .hand(P1, &[ISLAND])
        .library(P0, &[WOLF, ISLAND])
        .actions(&[
            kicks(P0, SPROUTLING),
            Resolve,
            ME.picks(WOLF),
            ME.has(Zone::Graveyard, WOLF, 1),
            ME.has(Zone::Hand, BEARS, 1),
            THEM.has_cards(Zone::Hand, 1),
        ]),
];

const RETURNED: &[Scenario] = &[
    Scenario::new("a kicked Murasa Sproutling returns your card with a kicker ability")
        .interaction(&[ROIL, CHALICE, GECKO, LIGHTNING])
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[SPROUTLING, FOREST])
        .graveyard(P0, &[BEARS, CHALICE, GECKO, ROIL])
        .graveyard(P1, &[LIGHTNING])
        .actions(&[
            kicks(P0, SPROUTLING),
            Resolve,
            ME.deciding(DecisionKind::Target, 2),
            ME.targets(CHALICE),
            Resolve,
            ME.has(Zone::Hand, CHALICE, 1),
            ME.has_cards(Zone::Graveyard, 3),
            // Only its own entering triggers it.
            ME.plays(FOREST),
            stack(0),
        ]),
    Scenario::new("a Murasa Sproutling that wasn't kicked returns nothing")
        .interaction(&[ROIL])
        .battlefield(P0, &[FOREST; 5])
        .hand(P0, &[SPROUTLING])
        .graveyard(P0, &[ROIL])
        .actions(&[ME.casts(SPROUTLING), Resolve, stack(0)]),
];

/// The scenarios of each card, by its name.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GECKO, DISCOUNT),
    (GECKO, MULTIKICKED),
    (CHRONICLER, REVEALED),
    (SPROUTLING, RETURNED),
];
