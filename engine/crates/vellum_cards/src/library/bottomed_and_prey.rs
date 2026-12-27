//! Scenarios for two costs of an activated ability: putting its own permanent on the bottom of a
//! library, and revealing its own card in a hand to mark a creature with a prey counter.

use vellum_card::CounterKind;
use vellum_card::PlayerDesignation::CitysBlessing;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const NAVIGATOR: &str = names::TIMESTREAM_NAVIGATOR;
const TETZIMOC: &str = names::TETZIMOC_PRIMAL_DEATH;
const TREASON: &str = names::ACT_OF_TREASON;
const COUNTERPART: &str = names::CACKLING_COUNTERPART;
const GROUNDS: &str = names::NESTING_GROUNDS;

const BEARS: &str = names::GRIZZLY_BEARS;
const SAMBAR: &str = names::WETLAND_SAMBAR;
const DREADMAW: &str = names::COLOSSAL_DREADMAW;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const SWAMP: &str = names::SWAMP;

const PREY: CounterKind = CounterKind::Prey;

/// "Put this creature on the bottom of its owner's library" as a cost ([CR 601.2h]): "The player
/// pays the total cost." The card is a new object in the library ([CR 400.7]), and the ability
/// stays on the stack without it. The Forest drawn in turn 2 shows whose turn that is.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
pub const BOTTOMED: &[Scenario] = &[
    Scenario::new("Timestream Navigator goes under the library before its extra turn")
        .battlefield(
            P0,
            &[
                NAVIGATOR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            ME.activates(NAVIGATOR, 0),
            ME.controls(NAVIGATOR, 0),
            ME.library_top(&[FOREST, FOREST, NAVIGATOR]),
            ME.designation(CitysBlessing, true),
            stack(1),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            ME.has(Zone::Hand, FOREST, 1),
            ME.library_top(&[FOREST, NAVIGATOR]),
        ]),
    Scenario::new("Timestream Navigator stays in the library when its ability is countered")
        .interaction(&[names::STIFLE])
        .battlefield(
            P0,
            &[
                NAVIGATOR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .library(P0, &[FOREST, FOREST])
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[names::STIFLE])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.activates(NAVIGATOR, 0),
            THEM.casts(names::STIFLE),
            stack(0),
            ME.library_top(&[FOREST, FOREST, NAVIGATOR]),
            advance_to(2, TurnStep::PrecombatMain),
            ME.has(Zone::Hand, FOREST, 0),
            THEM.has(Zone::Hand, FOREST, 1),
        ]),
    Scenario::new("Timestream Navigator needs the city's blessing")
        .battlefield(
            P0,
            &[
                NAVIGATOR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        // A land to play, so that the player is asked what to do.
        .hand(P0, &[ISLAND])
        .actions(&[
            ME.designation(CitysBlessing, false),
            ME.can_activate(NAVIGATOR, false),
        ]),
    Scenario::new("Summoning sickness stops Timestream Navigator")
        .permanents(
            P0,
            &[
                Permanent::new(NAVIGATOR).sick(),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
            ],
        )
        .hand(P0, &[ISLAND])
        .actions(&[
            ME.designation(CitysBlessing, true),
            ME.can_activate(NAVIGATOR, false),
        ]),
    Scenario::new("A stolen Timestream Navigator goes to its owner's library")
        .interaction(&[TREASON])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[TREASON])
        .library(P0, &[FOREST, FOREST])
        .battlefield(P1, &[NAVIGATOR])
        .library(P1, &[FOREST, FOREST])
        .actions(&[
            ME.casts(TREASON),
            Resolve,
            ME.designation(CitysBlessing, true),
            ME.activates(NAVIGATOR, 0),
            THEM.library_top(&[FOREST, FOREST, NAVIGATOR]),
            Resolve,
            advance_to(2, TurnStep::PrecombatMain),
            ME.has(Zone::Hand, FOREST, 1),
            THEM.has(Zone::Hand, FOREST, 0),
        ]),
    Scenario::new("A token copy of Timestream Navigator pays with itself and is gone")
        .interaction(&[COUNTERPART])
        .battlefield(
            P0,
            &[
                NAVIGATOR, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                ISLAND, ISLAND,
            ],
        )
        .hand(P0, &[COUNTERPART])
        .library(P0, &[FOREST; 4])
        .library(P1, &[FOREST; 4])
        .at(1, P0, TurnStep::End)
        .actions(&[
            ME.casts(COUNTERPART),
            Resolve,
            ME.controls(NAVIGATOR, 2),
            advance_to(3, TurnStep::PrecombatMain),
            ME.activates(NAVIGATOR, 0),
            ME.activates(NAVIGATOR, 0),
            stack(2),
            ME.controls(NAVIGATOR, 0),
            ME.library_top(&[FOREST, FOREST, FOREST, NAVIGATOR]),
            Resolve,
            Resolve,
            advance_to(5, TurnStep::PrecombatMain),
            ME.has(Zone::Hand, FOREST, 3),
            THEM.has(Zone::Hand, FOREST, 1),
        ]),
    // Ashnod's Altar would sacrifice the creature that the cost puts into a library.
    Scenario::new("Timestream Navigator can't also be sacrificed for its mana")
        .interaction(&[names::ASHNODS_ALTAR])
        .permanents(
            P0,
            &[
                Permanent::new(NAVIGATOR),
                Permanent::new(names::ASHNODS_ALTAR),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND),
                Permanent::new(ISLAND).tapped(),
                Permanent::new(ISLAND).tapped(),
                Permanent::new(ISLAND).tapped(),
                Permanent::new(ISLAND).tapped(),
                Permanent::new(ISLAND).tapped(),
                Permanent::new(ISLAND).tapped(),
            ],
        )
        .actions(&[
            ME.designation(CitysBlessing, true),
            ME.can_activate(NAVIGATOR, false),
        ]),
];

/// "Reveal this card from your hand" as a cost ([CR 701.20a]): "To reveal a card, show that card
/// to all players for a brief time." The card stays in the hand, so its owner can pay again. A
/// prey counter does nothing by itself ([CR 122.1]), and whatever put one on a creature, the
/// creature is destroyed if an opponent controls it.
///
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
/// [CR 701.20a]: https://yawgatog.com/resources/magic-rules/#R70120a
pub const PREYED: &[Scenario] = &[
    Scenario::new("Tetzimoc marks two creatures from the hand and destroys the opponent's")
        .battlefield(
            P0,
            &[
                BEARS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[TETZIMOC])
        .battlefield(P1, &[SAMBAR, DREADMAW])
        .actions(&[
            ME.activates(TETZIMOC, 0),
            ME.targets(BEARS),
            ME.has(Zone::Hand, TETZIMOC, 1),
            Resolve,
            ME.counters(BEARS, PREY, 1),
            ME.activates(TETZIMOC, 0),
            ME.targets(SAMBAR),
            Resolve,
            THEM.counters(SAMBAR, PREY, 1),
            THEM.pt(SAMBAR, 2, 1),
            ME.casts(TETZIMOC),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            THEM.controls(DREADMAW, 1),
        ]),
    Scenario::new("Tetzimoc destroys a creature that something else marked")
        .battlefield(P0, &[SWAMP; 6])
        .hand(P0, &[TETZIMOC])
        .permanents(
            P1,
            &[
                Permanent::new(SAMBAR).counters(PREY, 2),
                Permanent::new(DREADMAW),
            ],
        )
        .actions(&[
            ME.casts(TETZIMOC),
            Resolve,
            Resolve,
            THEM.has(Zone::Graveyard, SAMBAR, 1),
            THEM.controls(DREADMAW, 1),
        ]),
    Scenario::new("Tetzimoc marks nothing during another player's turn")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[SWAMP, MOUNTAIN])
        // The Bolt can be cast then, so the player is asked what to do.
        .hand(P0, &[TETZIMOC, names::LIGHTNING_BOLT])
        .battlefield(P1, &[FOREST, FOREST])
        .hand(P1, &[BEARS])
        .at(2, P1, TurnStep::PrecombatMain)
        .actions(&[THEM.casts(BEARS), ME.can_activate(TETZIMOC, false)]),
    Scenario::new("Tetzimoc destroys the creature that a prey counter was moved onto")
        .interaction(&[GROUNDS])
        .battlefield(
            P0,
            &[
                BEARS, GROUNDS, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[TETZIMOC])
        .battlefield(P1, &[SAMBAR])
        .actions(&[
            ME.activates(TETZIMOC, 0),
            ME.targets(BEARS),
            Resolve,
            ME.activates(GROUNDS, 1),
            ME.targets(BEARS),
            ME.targets(SAMBAR),
            Resolve,
            ME.counters(BEARS, PREY, 0),
            THEM.counters(SAMBAR, PREY, 1),
            ME.casts(TETZIMOC),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            THEM.has(Zone::Graveyard, SAMBAR, 1),
        ]),
    POD.titled("Tetzimoc destroys the marked creatures of both opponents")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[SWAMP; 8])
        .hand(P0, &[TETZIMOC])
        .battlefield(P1, &[SAMBAR])
        .battlefield(P2, &[BEARS, DREADMAW])
        .actions(&[
            Player(P0).activates(TETZIMOC, 0),
            Player(P0).targets(SAMBAR),
            Resolve,
            Player(P0).activates(TETZIMOC, 0),
            Player(P0).targets(BEARS),
            Resolve,
            Player(P0).casts(TETZIMOC),
            Resolve,
            Resolve,
            Player(P1).has(Zone::Graveyard, SAMBAR, 1),
            Player(P2).has(Zone::Graveyard, BEARS, 1),
            Player(P2).controls(DREADMAW, 1),
        ]),
];

/// This module's scenarios by the card that has the cost, which the oracles play as that
/// card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(NAVIGATOR, BOTTOMED), (TETZIMOC, PREYED)];
