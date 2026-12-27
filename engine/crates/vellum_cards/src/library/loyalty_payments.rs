//! Removing loyalty for crew and adding loyalty to a particular spell as it enters.

use vellum_card::CounterKind;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, stack};

use crate::{names, props};

const VEHICLE: &str = names::HEART_OF_KIRAN;
const WALKER: &str = props::PLANESWALKER.card;
const SPELL: &str = names::DARK_INTIMATIONS;
const BOLAS: &str = names::NICOL_BOLAS_PLANESWALKER;
const FADE: &str = names::FADE_FROM_MEMORY;
const I: &str = names::ISLAND;
const S: &str = names::SWAMP;
const M: &str = names::MOUNTAIN;
const LANDS: &[&str] = &[I, I, I, I, I, S, S, M];

const CREW: &[Scenario] = &[
    Scenario::new("Pay the last loyalty on another player's turn and resolve crew afterward")
        .at(2, P1, TurnStep::PrecombatMain)
        // Give the active player a response so the stack is observable after payment.
        .hand(P1, &[props::FLASH_CREATURE.card])
        .battlefield(P1, &[S; 3])
        .permanents(
            P0,
            &[
                Permanent::new(VEHICLE),
                Permanent::new(WALKER).counters(CounterKind::Loyalty, 1),
            ],
        )
        .actions(&[
            THEM.passes(),
            ME.activates(VEHICLE, 0),
            stack(1),
            ME.has(Zone::Graveyard, WALKER, 1),
            ME.creature(VEHICLE, false),
            Resolve,
            ME.creature(VEHICLE, true),
        ]),
    Scenario::new("Choose a planeswalker even after activating its loyalty ability")
        .interaction(&[BOLAS])
        .battlefield(P0, &[VEHICLE, WALKER, BOLAS])
        .battlefield(P1, &[names::FOREST])
        .actions(&[
            ME.activates(BOLAS, 0),
            ME.targets(names::FOREST),
            Resolve,
            ME.activates(VEHICLE, 0),
            ME.picks(BOLAS),
            ME.has_loyalty(BOLAS, 7),
            ME.has_loyalty(WALKER, 3),
            Resolve,
            ME.creature(VEHICLE, true),
        ]),
];

const ENTRY: &[Scenario] = &[
    Scenario::new("Two graveyard copies each give the same spell one more loyalty")
        .interaction(&[BOLAS])
        .graveyard(P0, &[SPELL, SPELL])
        .battlefield(P0, LANDS)
        .hand(P0, &[BOLAS])
        .actions(&[
            ME.casts(BOLAS),
            stack(3),
            Resolve,
            Resolve,
            ME.has(Zone::Exile, SPELL, 2),
            Resolve,
            ME.has_loyalty(BOLAS, 7),
        ]),
    Scenario::new("Exiling the graveyard card in response does not stop the entry effect")
        .interaction(&[BOLAS, FADE])
        .graveyard(P0, &[SPELL, I])
        .battlefield(P0, LANDS)
        .hand(P0, &[BOLAS])
        .battlefield(P1, &[S])
        .hand(P1, &[FADE])
        .actions(&[
            ME.casts(BOLAS),
            THEM.casts(FADE),
            THEM.targets(SPELL),
            stack(2),
            ME.has(Zone::Exile, SPELL, 1),
            Resolve,
            Resolve,
            ME.has_loyalty(BOLAS, 6),
        ]),
    Scenario::new("Countering the modified spell leaves no additional loyalty for the next one")
        .interaction(&[BOLAS])
        .graveyard(P0, &[SPELL])
        .battlefield(P0, &[I, I, I, I, I, S, S, M, I, I, I, I, I, S, S, M])
        .hand(P0, &[BOLAS, BOLAS])
        .battlefield(P1, &[I, I])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.casts(BOLAS),
            Resolve,
            ME.has(Zone::Exile, SPELL, 1),
            ME.passes(),
            THEM.casts(names::COUNTERSPELL),
            stack(0),
            ME.has(Zone::Graveyard, BOLAS, 1),
            ME.casts(BOLAS),
            Resolve,
            ME.has_loyalty(BOLAS, 5),
        ]),
    Scenario::new("A different planeswalker leaves the graveyard card in place")
        .graveyard(P0, &[SPELL])
        .battlefield(P0, &[I; 4])
        .hand(P0, &[WALKER])
        .actions(&[
            ME.casts(WALKER),
            stack(1),
            Resolve,
            ME.has_loyalty(WALKER, 3),
            ME.has(Zone::Graveyard, SPELL, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(VEHICLE, CREW), (SPELL, ENTRY)];
