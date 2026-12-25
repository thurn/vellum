//! What a cost sacrificed, asked whether it was modified (CR 700.9) after it has left: Lethal
//! Throwdown draws a card for a creature with a counter, and none for one that was not
//! modified or wore only an opponent's Aura.

use vellum_card::CounterKind;
use vellum_scenario::Permanent;
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, TurnStep, Zone};
use vellum_scenario_types::advance_to;

use crate::{names, props};

const THROWDOWN: &str = names::LETHAL_THROWDOWN;
const PACIFISM: &str = names::PACIFISM;
const SAMBAR: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;

const MAIN: Scenario = Scenario::new("a sacrifice")
    .at(1, P0, TurnStep::PrecombatMain)
    .hand(P0, &[THROWDOWN])
    .library(P0, &[names::ISLAND])
    .battlefield(P1, &[BEARS]);

pub const SCENARIOS: &[Scenario] = &[
    MAIN.titled("sacrificing a creature with a counter draws a card")
        .permanents(
            P0,
            &[
                Permanent::new(names::SWAMP),
                Permanent::new(SAMBAR).counters(CounterKind::PlusOne, 1),
            ],
        )
        .actions(&[
            ME.casts(THROWDOWN),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
    MAIN.titled("sacrificing an unmodified creature draws nothing")
        .battlefield(P0, &[names::SWAMP, SAMBAR])
        .actions(&[
            ME.casts(THROWDOWN),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Hand, 0),
        ]),
    // The one card in hand at the end is the one drawn for the turn.
    Scenario::new("an opponent's Aura does not make the sacrificed creature modified")
        .interaction(&[PACIFISM])
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[THROWDOWN])
        .library(P0, &[names::ISLAND, names::ISLAND])
        .battlefield(P0, &[names::SWAMP, SAMBAR])
        .permanents(P1, &[Permanent::new(BEARS).sick()])
        .battlefield(P1, &[names::PLAINS, names::PLAINS])
        .hand(P1, &[PACIFISM])
        .actions(&[
            THEM.casts(PACIFISM),
            THEM.targets(SAMBAR),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(THROWDOWN),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(THROWDOWN, SCENARIOS)];
