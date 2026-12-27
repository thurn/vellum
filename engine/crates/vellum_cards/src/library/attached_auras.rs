//! An amount that counts the Auras attached to creatures, Sage's Reverie's "each Aura you control
//! that's attached to a creature". The Aura's controller and what its host is are asked apart
//! ([CR 303.4e]), and a static ability counts again whenever either changes ([CR 611.3a]).
//!
//! [CR 303.4e]: https://yawgatog.com/resources/magic-rules/#R3034e
//! [CR 611.3a]: https://yawgatog.com/resources/magic-rules/#R6113a

use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const REVERIE: &str = names::SAGES_REVERIE;
/// An Aura that gives +1/+2.
const STRENGTH: &str = names::HOLY_STRENGTH;
/// Enchant permanent.
const CONFISCATE: &str = names::CONFISCATE;
/// Enchant enchantment.
const STEAL: &str = names::STEAL_ENCHANTMENT;
/// Enchant land.
const GROWTH: &str = names::WILD_GROWTH;
const MUTAVAULT: &str = names::MUTAVAULT;
/// A 2/2.
const BEARS: &str = props::GREEN_CREATURE.card;
/// A 2/1.
const ELK: &str = props::VANILLA.card;
const BOLT: &str = names::LIGHTNING_BOLT;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;

const ON_CREATURES: &[Scenario] = &[
    Scenario::new(
        "your Auras on an opponent's creature and on a token count beside Sage's Reverie",
    )
    .interaction(&[STRENGTH, names::RAISE_THE_ALARM])
    .hand(P0, &[names::RAISE_THE_ALARM, STRENGTH, STRENGTH, REVERIE])
    .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
    .battlefield(
        P0,
        &[
            PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS,
        ],
    )
    .battlefield(P1, &[ELK])
    .actions(&[
        ME.casts(names::RAISE_THE_ALARM),
        Resolve,
        ME.casts(STRENGTH),
        ME.targets("Soldier Token"),
        Resolve,
        ME.casts(STRENGTH),
        ME.targets(ELK),
        Resolve,
        ME.casts(REVERIE),
        ME.targets(BEARS),
        Resolve,
        stack(1),
        ME.pt(BEARS, 5, 5),
        Resolve,
        ME.has_cards(Zone::Hand, 3),
    ]),
    Scenario::new("the bonus grows with a later Aura, and the draw was counted once")
        .interaction(&[STRENGTH])
        .hand(P0, &[STRENGTH, REVERIE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS])
        .battlefield(P1, &[ELK])
        .actions(&[
            ME.casts(REVERIE),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.pt(BEARS, 3, 3),
            ME.casts(STRENGTH),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 5, 6),
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("two of Sage's Reverie on one creature each count both")
        .hand(P0, &[REVERIE, REVERIE])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS,
            ],
        )
        .battlefield(P1, &[ELK])
        .actions(&[
            ME.casts(REVERIE),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.casts(REVERIE),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 3),
            ME.pt(BEARS, 6, 6),
        ]),
    Scenario::new("an Aura with enchant permanent counts while it is attached to a creature")
        .interaction(&[CONFISCATE])
        .hand(P0, &[CONFISCATE, REVERIE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .battlefield(P1, &[ELK, BEARS])
        .actions(&[
            ME.casts(CONFISCATE),
            ME.targets(BEARS),
            Resolve,
            ME.casts(REVERIE),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.pt(BEARS, 4, 4),
        ]),
    Scenario::new("no card is drawn when Sage's Reverie loses its target")
        .interaction(&[BOLT])
        .hand(P0, &[REVERIE])
        .hand(P1, &[BOLT])
        .library(P0, &[ISLAND, ISLAND])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, BEARS])
        .battlefield(P1, &[ELK, names::MOUNTAIN])
        .actions(&[
            ME.casts(REVERIE),
            ME.targets(BEARS),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            // Sage's Reverie follows at once, with nothing for either player to do before it.
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, REVERIE, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// The enters ability counts as it resolves ([CR 608.2h]), so Sage's Reverie counts itself only if
/// it is still on the battlefield then.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
const LEFT_FIRST: &[Scenario] =
    &[
        Scenario::new("Sage's Reverie destroyed before its ability resolves isn't counted")
            .interaction(&[STRENGTH, names::NATURALIZE])
            .hand(P0, &[STRENGTH, REVERIE])
            .hand(P1, &[names::NATURALIZE])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS])
            .battlefield(P1, &[ELK, FOREST, FOREST])
            .actions(&[
                ME.casts(STRENGTH),
                ME.targets(BEARS),
                Resolve,
                ME.casts(REVERIE),
                ME.targets(BEARS),
                Resolve,
                stack(1),
                ME.passes(),
                THEM.casts(names::NATURALIZE),
                THEM.targets(REVERIE),
                // The ability follows at once, with nothing for either player to do before it.
                Resolve,
                ME.pt(BEARS, 3, 4),
                stack(0),
                ME.has_cards(Zone::Hand, 1),
            ]),
    ];

/// What the host is and who controls the Aura change after Sage's Reverie has entered.
const CHANGES: &[Scenario] = &[
    Scenario::new("an Aura on a land counts only while the land is a creature")
        .interaction(&[GROWTH, MUTAVAULT])
        .hand(P0, &[GROWTH, REVERIE])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .battlefield(
            P0,
            &[
                MUTAVAULT, PLAINS, PLAINS, PLAINS, PLAINS, FOREST, FOREST, BEARS,
            ],
        )
        .battlefield(P1, &[ELK])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(MUTAVAULT),
            Resolve,
            ME.casts(REVERIE),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.has_cards(Zone::Hand, 1),
            ME.pt(BEARS, 3, 3),
            ME.activates(MUTAVAULT, 1),
            Resolve,
            ME.creature(MUTAVAULT, true),
            ME.pt(BEARS, 4, 4),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.creature(MUTAVAULT, false),
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("an Aura that an opponent takes stops counting where it is")
        .interaction(&[STRENGTH, STEAL])
        .hand(P0, &[STRENGTH, REVERIE])
        .hand(P1, &[STEAL])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS])
        .battlefield(P1, &[ELK, ISLAND, ISLAND])
        .actions(&[
            ME.casts(STRENGTH),
            ME.targets(BEARS),
            Resolve,
            ME.casts(REVERIE),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.pt(BEARS, 5, 6),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STEAL),
            THEM.targets(STRENGTH),
            Resolve,
            THEM.controls(STRENGTH, 1),
            ME.pt(BEARS, 4, 5),
        ]),
    Scenario::new("a stolen Sage's Reverie counts its new controller's Auras")
        .interaction(&[STRENGTH, STEAL])
        .hand(P0, &[STRENGTH, REVERIE])
        .hand(P1, &[STEAL])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS])
        .battlefield(P1, &[ELK, ISLAND, ISLAND])
        .actions(&[
            ME.casts(STRENGTH),
            ME.targets(BEARS),
            Resolve,
            ME.casts(REVERIE),
            ME.targets(BEARS),
            Resolve,
            Resolve,
            ME.pt(BEARS, 5, 6),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(STEAL),
            THEM.targets(REVERIE),
            Resolve,
            THEM.controls(REVERIE, 1),
            // Sage's Reverie is the only Aura its new controller has on a creature.
            ME.pt(BEARS, 4, 5),
        ]),
    POD.titled("your Aura on a third player's creature counts, and that player's own does not")
        .interaction(&[ADELINE, URZA, REKI, STRENGTH])
        .at(3, P2, TurnStep::PrecombatMain)
        .hand(P2, &[STRENGTH])
        .hand(P0, &[STRENGTH, REVERIE])
        .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEARS])
        .permanents(P2, &[Permanent::new(PLAINS), Permanent::new(ELK).tapped()])
        .actions(&[
            Player(P2).casts(STRENGTH),
            Player(P2).targets(BEARS),
            Resolve,
            advance_to(4, TurnStep::PrecombatMain),
            ME.casts(STRENGTH),
            ME.targets(ELK),
            Resolve,
            ME.casts(REVERIE),
            ME.targets(BEARS),
            Resolve,
            ME.pt(BEARS, 5, 6),
            Resolve,
            ME.has_cards(Zone::Hand, 3),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as that card's
/// ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (REVERIE, ON_CREATURES),
    (REVERIE, LEFT_FIRST),
    (REVERIE, CHANGES),
];
