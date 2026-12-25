//! A permanent that becomes a copy of a card in exile that its ability chose or has just exiled:
//! Assimilation Aegis and Lazav, Familiar Stranger.

use vellum_engine::state::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const AEGIS: &str = names::ASSIMILATION_AEGIS;
const LAZAV: &str = names::LAZAV_FAMILIAR_STRANGER;
const RESONATOR: &str = names::STRIONIC_RESONATOR;
/// 2/1.
const ELK: &str = props::VANILLA.card;
/// 2/2.
const BEAR: &str = props::GREEN_CREATURE.card;
/// 3/1 with flying.
const SPIRIT: &str = props::FLIER.card;
/// 3/3.
const WOLF: &str = props::GREEN_WHITE_CREATURE.card;
const REMOVAL: &str = props::REMOVAL.card;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;

/// "Whenever this Equipment becomes attached to a creature, for as long as this Equipment remains
/// attached to it, that creature becomes a copy of a creature card exiled with this Equipment."
/// The copy ends as the Equipment moves or leaves, and never begins if it has moved first
/// ([CR 611.2b]). The cards are those the first ability exiled ([CR 607.2a]).
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
/// [CR 611.2b]: https://yawgatog.com/resources/magic-rules/#R6112b
const WHILE_ATTACHED: &[Scenario] = &[
    Scenario::new("an equipped creature becomes a copy of the card its Equipment exiled")
        .hand(P0, &[AEGIS])
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ELK])
        .battlefield(P1, &[SPIRIT])
        .actions(&[
            ME.casts(AEGIS),
            Resolve,
            ME.target_count(1),
            ME.targets(SPIRIT),
            Resolve,
            THEM.has(Zone::Exile, SPIRIT, 1),
            ME.activates(AEGIS, 2),
            Resolve,
            Resolve,
            ME.controls(ELK, 0),
            ME.pt(SPIRIT, 3, 1),
        ]),
    Scenario::new("an Equipment that moves ends one copy and makes another")
        .hand(P0, &[AEGIS])
        .battlefield(
            P0,
            &[
                PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ELK, BEAR,
            ],
        )
        .battlefield(P1, &[SPIRIT])
        .actions(&[
            ME.casts(AEGIS),
            Resolve,
            ME.target_count(1),
            ME.targets(SPIRIT),
            Resolve,
            ME.activates(AEGIS, 2),
            ME.targets(ELK),
            Resolve,
            Resolve,
            ME.controls(ELK, 0),
            ME.activates(AEGIS, 2),
            ME.targets(BEAR),
            Resolve,
            Resolve,
            ME.pt(ELK, 2, 1),
            ME.controls(BEAR, 0),
            ME.pt(SPIRIT, 3, 1),
        ]),
    Scenario::new("an Equipment that exiled nothing leaves its creature as it was")
        .hand(P0, &[AEGIS])
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ELK])
        .actions(&[
            ME.casts(AEGIS),
            Resolve,
            ME.target_count(0),
            Resolve,
            ME.activates(AEGIS, 2),
            Resolve,
            Resolve,
            ME.pt(ELK, 2, 1),
        ]),
    Scenario::new("an Equipment that leaves ends the copy and gives the card back")
        .hand(P0, &[AEGIS])
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ELK])
        .hand(P1, &[REMOVAL])
        .battlefield(P1, &[SPIRIT, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(AEGIS),
            Resolve,
            ME.target_count(1),
            ME.targets(SPIRIT),
            Resolve,
            ME.activates(AEGIS, 2),
            Resolve,
            Resolve,
            ME.controls(ELK, 0),
            ME.passes(),
            THEM.casts(REMOVAL),
            THEM.targets(AEGIS),
            ME.pt(ELK, 2, 1),
            THEM.controls(SPIRIT, 1),
        ]),
    Scenario::new("an Equipment that left before its ability resolves copies nothing")
        .hand(P0, &[AEGIS])
        .battlefield(P0, &[PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ELK])
        .hand(P1, &[REMOVAL])
        .battlefield(P1, &[SPIRIT, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(AEGIS),
            Resolve,
            ME.target_count(1),
            ME.targets(SPIRIT),
            Resolve,
            ME.activates(AEGIS, 2),
            Resolve,
            ME.passes(),
            THEM.casts(REMOVAL),
            THEM.targets(AEGIS),
            ME.pt(ELK, 2, 1),
        ]),
    // The ability that exiles is copied, so two cards are exiled with one Equipment.
    Scenario::new("its controller chooses which of two exiled cards the creature copies")
        .interaction(&[RESONATOR])
        .hand(P0, &[AEGIS])
        .battlefield(
            P0,
            &[
                PLAINS, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, RESONATOR, ELK,
            ],
        )
        .battlefield(P1, &[SPIRIT, WOLF])
        .actions(&[
            ME.casts(AEGIS),
            Resolve,
            ME.target_count(1),
            ME.targets(SPIRIT),
            ME.activates(RESONATOR, 0),
            Resolve,
            ME.targets(WOLF),
            Resolve,
            Resolve,
            THEM.has(Zone::Exile, SPIRIT, 1),
            THEM.has(Zone::Exile, WOLF, 1),
            ME.activates(AEGIS, 2),
            Resolve,
            Resolve,
            ME.picks(WOLF),
            ME.controls(ELK, 0),
            ME.pt(WOLF, 3, 3),
        ]),
];

/// "Whenever you commit a crime, put a +1/+1 counter on Lazav. Then you may exile a card from a
/// graveyard. If a creature card was exiled this way, you may have Lazav become a copy of that card
/// until end of turn." Lazav keeps its counters as it becomes the copy, since copying
/// changes none ([CR 707.2]: "Other effects ..., status, counters, and stickers are not copied").
///
/// [CR 707.2]: https://yawgatog.com/resources/magic-rules/#R7072
const JUST_EXILED: &[Scenario] = &[
    Scenario::new("a permanent becomes a copy of the card it exiled until end of turn")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ELK])
        .graveyard(P1, &[SPIRIT])
        .library(P0, &[ISLAND; 4])
        .library(P1, &[ISLAND; 4])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.yes(),
            ME.yes(),
            THEM.has(Zone::Exile, SPIRIT, 1),
            ME.controls(LAZAV, 0),
            ME.pt(SPIRIT, 4, 2),
            Resolve,
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.pt(LAZAV, 2, 5),
        ]),
    Scenario::new("a player may exile a creature card and copy nothing")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ELK])
        .graveyard(P0, &[SPIRIT])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.yes(),
            ME.no(),
            ME.has(Zone::Exile, SPIRIT, 1),
            ME.pt(LAZAV, 2, 5),
        ]),
    Scenario::new("a card of another kind is exiled and copied by nothing")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ELK])
        .graveyard(P1, &[PLAINS])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.yes(),
            THEM.has(Zone::Exile, PLAINS, 1),
            ME.pt(LAZAV, 2, 5),
        ]),
    Scenario::new("a player picks the card to exile among every graveyard")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ELK])
        .graveyard(P0, &[BEAR])
        .graveyard(P1, &[SPIRIT])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.yes(),
            ME.picks(SPIRIT),
            ME.yes(),
            THEM.has(Zone::Exile, SPIRIT, 1),
            ME.has(Zone::Graveyard, BEAR, 1),
            ME.pt(SPIRIT, 4, 2),
            Resolve,
        ]),
    Scenario::new("a player may exile no card")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND, ISLAND])
        .battlefield(P1, &[ELK])
        .graveyard(P1, &[SPIRIT])
        .actions(&[
            ME.casts(REMOVAL),
            Resolve,
            ME.no(),
            THEM.has(Zone::Graveyard, SPIRIT, 1),
            ME.counters(LAZAV, CounterKind::PlusOne, 1),
            ME.pt(LAZAV, 2, 5),
        ]),
    Scenario::new("the card is exiled though what would copy it has left")
        .hand(P0, &[REMOVAL])
        .battlefield(P0, &[LAZAV, ISLAND, ISLAND, ISLAND])
        .hand(P1, &[REMOVAL])
        .battlefield(P1, &[ELK, ISLAND, ISLAND, ISLAND])
        .graveyard(P1, &[SPIRIT])
        .actions(&[
            ME.casts(REMOVAL),
            THEM.casts(REMOVAL),
            THEM.targets(LAZAV),
            Resolve,
            ME.yes(),
            ME.picks(SPIRIT),
            ME.has(Zone::Hand, LAZAV, 1),
            THEM.has(Zone::Exile, SPIRIT, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(AEGIS, WHILE_ATTACHED), (LAZAV, JUST_EXILED)];
