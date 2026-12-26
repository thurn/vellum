//! Static abilities that count: the mana values among the cards in a graveyard ([CR 202.3]), the
//! counters among creatures or on an equipped permanent ([CR 122.1]), and the cards exiled with a
//! permanent ([CR 607.2a]). Also equip planeswalker ([CR 702.6e]) and a requirement to attack the
//! player who controls the enchanted creature ([CR 508.1d]).
//!
//! [CR 202.3]: https://yawgatog.com/resources/magic-rules/#R2023
//! [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
//! [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
//! [CR 702.6e]: https://yawgatog.com/resources/magic-rules/#R7026e
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const INFILTRATOR: &str = names::SYNDICATE_INFILTRATOR;
const NEWSIE: &str = names::SNOOPING_NEWSIE;
const BRUISER: &str = names::BACKSTREET_BRUISER;
const LUXIOR: &str = names::LUXIOR_GIADAS_GIFT;
const HEARSE: &str = names::UNLICENSED_HEARSE;
const ENEMY: &str = names::PUBLIC_ENEMY;

/// Mana value 1, 2, 2, 3 and 4.
const ARTIFACT: &str = props::ARTIFACT.card;
const ELK: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const SPIRIT: &str = props::FLIER.card;
const WALKER: &str = props::PLANESWALKER.card;
/// A sorcery of mana value 1 that puts a creature into its owner's library.
const TUCK: &str = props::SORCERY.card;
const ISLAND: &str = names::ISLAND;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// "As long as there are five or more mana values among cards in your graveyard".
const MANA_VALUES: &[Scenario] = &[
    Scenario::new("a land's mana value of 0 is one of five in your graveyard")
        .battlefield(P0, &[INFILTRATOR])
        .graveyard(P0, &[ISLAND, ARTIFACT, ELK, SPIRIT, WALKER])
        .actions(&[ME.pt(INFILTRATOR, 5, 5)]),
    Scenario::new("two cards of one mana value count once, and another graveyard not at all")
        .battlefield(P0, &[INFILTRATOR])
        .graveyard(P0, &[ARTIFACT, ELK, BEARS, SPIRIT, WALKER])
        .graveyard(P1, &[ISLAND])
        .actions(&[ME.pt(INFILTRATOR, 3, 3)]),
    Scenario::new("a fifth mana value is counted as its card is put into your graveyard")
        .battlefield(P0, &[INFILTRATOR, PLAINS])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[TUCK])
        .graveyard(P0, &[ISLAND, ELK, SPIRIT, WALKER])
        .actions(&[
            ME.pt(INFILTRATOR, 3, 3),
            ME.casts(TUCK),
            ME.targets(BEARS),
            Resolve,
            ME.pt(INFILTRATOR, 5, 5),
        ]),
    Scenario::new("the bonus ends as a card leaves your graveyard")
        .interaction(&[HEARSE])
        .battlefield(P0, &[INFILTRATOR, HEARSE])
        .graveyard(P0, &[ISLAND, ARTIFACT, ELK, SPIRIT, WALKER])
        .actions(&[
            ME.pt(INFILTRATOR, 5, 5),
            ME.activates(HEARSE, 0),
            ME.target_count(1),
            ME.targets(WALKER),
            Resolve,
            ME.pt(INFILTRATOR, 3, 3),
        ]),
];

const MILLED: &[Scenario] = &[
    Scenario::new("the cards it mills bring the fifth mana value")
        .battlefield(P0, &[ISLAND, SWAMP])
        .hand(P0, &[NEWSIE])
        .graveyard(P0, &[ARTIFACT, ELK, SPIRIT])
        .library(P0, &[ISLAND, WALKER, ISLAND])
        .actions(&[
            ME.casts(NEWSIE),
            Resolve,
            ME.pt(NEWSIE, 2, 2),
            Resolve,
            ME.pt(NEWSIE, 3, 3),
        ]),
];

/// "As long as there are two or more counters among creatures you control".
const COUNTERS_AMONG: &[Scenario] = &[
    Scenario::new("counters of two kinds on two creatures let it attack")
        .permanents(
            P0,
            &[
                Permanent::new(BRUISER),
                Permanent::new(ELK)
                    .counters(CounterKind::PlusOne, 1)
                    .tapped(),
                Permanent::new(BEARS)
                    .counters(CounterKind::Charge, 1)
                    .tapped(),
            ],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BRUISER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    Scenario::new("counters on a planeswalker or on their creature don't let it attack")
        .permanents(
            P0,
            &[
                Permanent::new(BRUISER),
                Permanent::new(WALKER).counters(CounterKind::Loyalty, 3),
                Permanent::new(ELK).counters(CounterKind::PlusOne, 1),
            ],
        )
        .permanents(
            P1,
            &[Permanent::new(BEARS).counters(CounterKind::PlusOne, 2)],
        )
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // The Elk, or no more attackers.
            ME.deciding(DecisionKind::Attacker, 2),
        ]),
];

/// "Equipped creature gets +1/+1 for each counter on it." and "Equip planeswalker {1}".
const EQUIPPED: &[Scenario] = &[
    Scenario::new("an equipped planeswalker is a creature as large as its loyalty")
        .permanents(
            P0,
            &[
                Permanent::new(LUXIOR),
                Permanent::new(ISLAND),
                Permanent::new(WALKER).counters(CounterKind::Loyalty, 3),
            ],
        )
        .actions(&[
            ME.activates(LUXIOR, 2),
            Resolve,
            ME.creature(WALKER, true),
            ME.pt(WALKER, 3, 3),
            // Its loyalty abilities can still be activated.
            ME.activates(WALKER, 0),
            ME.targets_player(ME),
            ME.pt(WALKER, 5, 5),
        ]),
    Scenario::new("damage removes no loyalty counters from an equipped planeswalker")
        .permanents(
            P0,
            &[
                Permanent::new(LUXIOR),
                Permanent::new(ISLAND),
                Permanent::new(WALKER).counters(CounterKind::Loyalty, 3),
            ],
        )
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.activates(LUXIOR, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WALKER),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.controls(WALKER, 1),
            ME.counters(WALKER, CounterKind::Loyalty, 3),
        ]),
    Scenario::new("an equipped planeswalker with no loyalty counter dies as a 0/0")
        .permanents(
            P0,
            &[
                Permanent::new(LUXIOR),
                Permanent::new(ISLAND),
                Permanent::new(WALKER).counters(CounterKind::Loyalty, 1),
                Permanent::new(BEARS),
            ],
        )
        .actions(&[
            ME.activates(LUXIOR, 2),
            Resolve,
            ME.pt(WALKER, 1, 1),
            ME.activates(WALKER, 2),
            ME.targets(BEARS),
            ME.has(Zone::Graveyard, WALKER, 1),
            ME.controls(LUXIOR, 1),
        ]),
    Scenario::new("+1/+1 counters on an equipped creature count for its bonus too")
        .permanents(
            P0,
            &[
                Permanent::new(LUXIOR),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ELK).counters(CounterKind::PlusOne, 2),
            ],
        )
        .actions(&[ME.activates(LUXIOR, 3), Resolve, ME.pt(ELK, 6, 5)]),
];

/// "Unlicensed Hearse's power and toughness are each equal to the number of cards exiled with it."
const EXILED_WITH: &[Scenario] =
    &[
        Scenario::new("the cards exiled with it are its power and toughness")
            .battlefield(P0, &[HEARSE, ELK])
            .graveyard(P0, &[ISLAND])
            .graveyard(P1, &[BEARS, SPIRIT])
            .actions(&[
                ME.activates(HEARSE, 0),
                ME.target_count(2),
                // The Spirit is the one other target left.
                ME.targets(BEARS),
                Resolve,
                THEM.has_cards(Zone::Exile, 2),
                ME.activates(HEARSE, 2),
                Resolve,
                ME.creature(HEARSE, true),
                ME.pt(HEARSE, 2, 2),
            ]),
    ];

/// "All creatures attack enchanted creature's controller each combat if able."
const ENEMIES: &[Scenario] = &[
    Scenario::new("your creatures must attack the player rather than their planeswalker")
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BEARS, SPIRIT])
        .permanents(
            P1,
            &[
                Permanent::new(ELK).tapped(),
                Permanent::new(WALKER).counters(CounterKind::Loyalty, 3),
            ],
        )
        .hand(P0, &[ENEMY])
        .actions(&[
            ME.casts(ENEMY),
            ME.targets(ELK),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // Either creature: attacking with nothing isn't offered.
            ME.deciding(DecisionKind::Attacker, 2),
            // The Spirit is then the only one left, and it must attack too.
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            THEM.has_loyalty(WALKER, 3),
        ]),
    POD.titled("your creature must attack that one of two opponents")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, BEARS])
        .permanents(P1, &[Permanent::new(ELK).tapped()])
        .hand(P0, &[ENEMY])
        .actions(&[
            ME.casts(ENEMY),
            ME.targets(ELK),
            Resolve,
            // The Bears must attack player 1, so nothing is asked.
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(38),
            Player(P2).life(40),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (INFILTRATOR, MANA_VALUES),
    (NEWSIE, MILLED),
    (BRUISER, COUNTERS_AMONG),
    (LUXIOR, EQUIPPED),
    (HEARSE, EXILED_WITH),
    (ENEMY, ENEMIES),
];
