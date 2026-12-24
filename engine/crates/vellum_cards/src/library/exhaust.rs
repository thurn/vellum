//! Exhaust abilities that other cards watch, copy, make cheaper and let be activated again: a
//! trigger on activating one ([`vellum_engine::card::Act::ActivatesExhaust`]), "you may activate
//! exhaust abilities as though they haven't been activated"
//! ([`vellum_engine::card::PlayerRules::ACTIVATE_EXHAUST_AGAIN`]), and static abilities that
//! change what some activated abilities cost ([`vellum_engine::card::AbilityCost`]).

use vellum_card::{CounterKind, ManaColor, TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const JOCKEY: &str = names::ADRENALINE_JOCKEY;
const EXPERT: &str = names::AFTERBURNER_EXPERT;
const HIVE: &str = names::RANGERS_AETHERHIVE;
const VEHICLE: &str = names::RANGERS_REFUELER;
const AUTOMATON: &str = names::PIT_AUTOMATON;
const ELF: &str = names::ELVISH_REFUELER;
const SCHOLAR: &str = names::BOOM_SCHOLAR;
const CHARIOT: &str = names::SKYSEERS_CHARIOT;
const LOOT: &str = names::LOOT_THE_PATHFINDER;
const MAI: &str = names::MAI_JADED_EDGE;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

/// "Whenever you activate an exhaust ability" goes on the stack above the ability and resolves
/// first, for a mana ability too, and only for its controller's activations.
pub const WATCHED: &[Scenario] = &[
    Scenario::new("Adrenaline Jockey's counter comes before the exhaust ability resolves")
        .interaction(&[MAI])
        .battlefield(P0, &[JOCKEY, MAI, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.activates(MAI, 1),
            stack(2),
            Resolve,
            ME.counters(JOCKEY, CounterKind::PlusOne, 1),
            ME.counters(MAI, CounterKind::DoubleStrike, 0),
            Resolve,
            ME.counters(MAI, CounterKind::DoubleStrike, 1),
        ]),
    Scenario::new("Adrenaline Jockey ignores an opponent's exhaust ability")
        .interaction(&[MAI])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[JOCKEY])
        .battlefield(P1, &[MAI, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            THEM.activates(MAI, 1),
            stack(1),
            Resolve,
            ME.counters(JOCKEY, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("Adrenaline Jockey sees an exhaust ability that is a mana ability")
        .interaction(&[LOOT])
        .battlefield(P0, &[JOCKEY, LOOT, FOREST])
        .actions(&[
            ME.activates(LOOT, 0),
            ME.chooses_color(vellum_card::Colors::RED),
            ME.mana(ManaColor::Red, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.counters(JOCKEY, CounterKind::PlusOne, 1),
        ]),
    Scenario::new("Adrenaline Jockey punishes a spell cast in another player's turn")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(P0, &[JOCKEY, MOUNTAIN])
        .hand(P0, &[names::LIGHTNING_BOLT])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[names::LIGHTNING_BOLT])
        .actions(&[
            // In P0's own turn, P0's spell costs them nothing more, and P1's costs P1 4 life.
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            stack(1),
            THEM.casts(names::LIGHTNING_BOLT),
            THEM.targets_player(ME),
            // P1's Bolt costs them 4 life and P0's deals them 3.
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.life(17),
            THEM.life(13),
        ]),
];

/// The trigger that works in a graveyard, and its own exhaust ability from there.
pub const FROM_GRAVEYARD: &[Scenario] = &[
    Scenario::new("Afterburner Expert returns from the graveyard for another exhaust ability")
        .interaction(&[MAI])
        .graveyard(P0, &[EXPERT])
        .battlefield(P0, &[MAI, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.activates(MAI, 1),
            stack(2),
            Resolve,
            ME.controls(EXPERT, 1),
            ME.has(Zone::Graveyard, EXPERT, 0),
        ]),
    Scenario::new("Afterburner Expert on the battlefield doesn't trigger on its own exhaust")
        .battlefield(P0, &[EXPERT, FOREST, FOREST, FOREST, FOREST])
        .actions(&[
            ME.activates(EXPERT, 0),
            stack(1),
            Resolve,
            ME.counters(EXPERT, CounterKind::PlusOne, 2),
        ]),
];

/// The other two that trigger on it.
pub const THOPTERS: &[Scenario] =
    &[
        Scenario::new("Rangers' Aetherhive makes a Thopter for an exhaust ability")
            .interaction(&[MAI])
            .battlefield(P0, &[HIVE, MAI, MOUNTAIN, MOUNTAIN, MOUNTAIN])
            .actions(&[
                ME.activates(MAI, 1),
                Resolve,
                ME.token_pt("Thopter Token", 1, 1),
            ]),
    ];

pub const DRAWS: &[Scenario] =
    &[
        Scenario::new("Rangers' Refueler draws for its own exhaust ability before it resolves")
            .battlefield(P0, &[VEHICLE, ISLAND, ISLAND, ISLAND, ISLAND])
            .library(P0, &[ISLAND, ISLAND])
            .actions(&[
                ME.activates(VEHICLE, 1),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                ME.creature(VEHICLE, false),
                Resolve,
                ME.creature(VEHICLE, true),
                ME.pt(VEHICLE, 4, 4),
            ]),
    ];

/// "When you next activate an exhaust ability that isn't a mana ability this turn, copy it."
pub const COPIED: &[Scenario] = &[
    Scenario::new("Pit Automaton copies the next exhaust ability with a new target")
        .interaction(&[LOOT])
        .battlefield(P0, &[AUTOMATON, LOOT, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.activates(AUTOMATON, 1),
            Resolve,
            ME.activates(LOOT, 2),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.targets_player(ME),
            stack(2),
            Resolve,
            ME.life(17),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("Pit Automaton waits past the exhaust mana ability that pays, and copies once")
        .interaction(&[LOOT, MAI])
        .battlefield(P0, &[AUTOMATON, LOOT, MAI, FOREST, FOREST, FOREST])
        .actions(&[
            ME.activates(AUTOMATON, 1),
            Resolve,
            // The last Forest pays for Loot's three mana, which pay for Mai's {3}.
            ME.activates(MAI, 1),
            ME.tapped(LOOT, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.counters(MAI, CounterKind::DoubleStrike, 2),
        ]),
    Scenario::new("Pit Automaton's mana pays for an ability and not for a spell")
        .interaction(&[ELF])
        .battlefield(P0, &[AUTOMATON, ELF, FOREST])
        .hand(P0, &[props::GREEN_CREATURE.card])
        .actions(&[
            // The Automaton and the Forest could make {1}{G}, but only for the ability.
            ME.can_activate(ELF, true),
            ME.activates(ELF, 1),
            Resolve,
            ME.counters(ELF, CounterKind::PlusOne, 1),
            ME.tapped(AUTOMATON, 1),
        ]),
    Scenario::new("Pit Automaton copies an exhaust ability that was countered in response")
        .interaction(&[MAI, names::STIFLE])
        .battlefield(
            P0,
            &[
                AUTOMATON, MAI, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .battlefield(P1, &[ISLAND])
        .hand(P1, &[names::STIFLE])
        .actions(&[
            ME.activates(AUTOMATON, 1),
            Resolve,
            ME.activates(MAI, 1),
            stack(2),
            THEM.casts(names::STIFLE),
            THEM.targets(MAI),
            advance_to(1, TurnStep::BeginningOfCombat),
            THEM.has(Zone::Graveyard, names::STIFLE, 1),
            ME.counters(MAI, CounterKind::DoubleStrike, 1),
        ]),
];

/// "During your turn, as long as you haven't activated an exhaust ability this turn, you may
/// activate exhaust abilities as though they haven't been activated."
pub const AGAIN: &[Scenario] = &[
    Scenario::new("Elvish Refueler activates an exhaust ability again, once each turn of its own")
        .battlefield(P0, &[ELF, FOREST, FOREST, FOREST, FOREST])
        .library(P0, &[FOREST; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(ELF, 1),
            Resolve,
            // It has activated one this turn, so the ability stays spent.
            ME.can_activate(ELF, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.can_activate(ELF, true),
            ME.activates(ELF, 1),
            Resolve,
            ME.counters(ELF, CounterKind::PlusOne, 2),
            ME.can_activate(ELF, false),
        ]),
    Scenario::new("Elvish Refueler lets no spent ability go again after a fresh one")
        .interaction(&[MAI])
        .battlefield(P0, &[ELF, MAI, FOREST, FOREST, FOREST, FOREST, FOREST])
        .library(P0, &[FOREST; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(ELF, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.can_activate(ELF, true),
            ME.activates(MAI, 1),
            Resolve,
            ME.can_activate(ELF, false),
        ]),
    Scenario::new("Elvish Refueler lets a spent mana ability pay again for a spell")
        .interaction(&[LOOT])
        .battlefield(P0, &[ELF, LOOT, FOREST])
        .hand(P0, &[props::GREEN_CREATURE.card])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(LOOT, 0),
            ME.chooses_color(vellum_card::Colors::RED),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            // {1}{G} from the Forest and Loot alone.
            ME.casts(props::GREEN_CREATURE.card),
            Resolve,
            ME.controls(props::GREEN_CREATURE.card, 1),
            ME.tapped(LOOT, 1),
            ME.can_activate(ELF, false),
        ]),
    Scenario::new("Elvish Refueler lets no spent mana ability pay for an exhaust ability")
        .interaction(&[LOOT])
        .battlefield(P0, &[ELF, LOOT, FOREST])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.activates(LOOT, 0),
            ME.chooses_color(vellum_card::Colors::RED),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            // {1}{G} needs Loot's spent mana ability, which can't follow the Elf's.
            ME.can_activate(ELF, false),
        ]),
];

/// "Exhaust abilities of other permanents you control cost {2} less to activate."
pub const CHEAPER: &[Scenario] = &[
    Scenario::new("Boom Scholar takes {2} off another permanent's exhaust ability")
        .interaction(&[MAI])
        .battlefield(P0, &[SCHOLAR, MAI, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.activates(MAI, 1),
            Resolve,
            ME.counters(MAI, CounterKind::DoubleStrike, 1),
            ME.tapped(MOUNTAIN, 1),
        ]),
    Scenario::new("Boom Scholar's own exhaust ability costs all of {4}{R}{G}")
        .battlefield(P0, &[SCHOLAR, FOREST, FOREST, FOREST, MOUNTAIN, MOUNTAIN])
        // The land to play keeps P0's priority a decision.
        .hand(P0, &[ISLAND])
        .actions(&[ME.can_activate(SCHOLAR, false)]),
    Scenario::new("Two Boom Scholars make each other's exhaust ability cost {2} less")
        .battlefield(P0, &[SCHOLAR, SCHOLAR, FOREST, FOREST, FOREST, MOUNTAIN])
        .actions(&[
            ME.activates(SCHOLAR, 1),
            Resolve,
            ME.tapped(FOREST, 3),
            ME.tapped(MOUNTAIN, 1),
            ME.counters(SCHOLAR, CounterKind::PlusOne, 2),
        ]),
    Scenario::new("Boom Scholar doesn't make an opponent's exhaust ability cheaper")
        .interaction(&[MAI])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SCHOLAR])
        .battlefield(P1, &[MAI, MOUNTAIN, MOUNTAIN])
        .hand(P1, &[ISLAND])
        .actions(&[THEM.can_activate(MAI, false)]),
];

/// "Activated abilities of sources with the chosen name cost {2} more to activate."
pub const DEARER: &[Scenario] = &[
    Scenario::new("Skyseer's Chariot makes the named card's ability cost {2} more")
        .interaction(&[MAI])
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MAI,
            ],
        )
        .hand(P0, &[CHARIOT])
        .actions(&[
            ME.casts(CHARIOT),
            // Mai's prowess, and then the Chariot.
            Resolve,
            Resolve,
            ME.names(MAI),
            ME.controls(CHARIOT, 1),
            ME.activates(MAI, 1),
            stack(1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.counters(MAI, CounterKind::DoubleStrike, 1),
            ME.tapped(MOUNTAIN, 5),
        ]),
    Scenario::new("Skyseer's Chariot gives the named card's free mana ability a price")
        .interaction(&[names::LLANOWAR_ELVES])
        .battlefield(P0, &[PLAINS, PLAINS, names::LLANOWAR_ELVES])
        .hand(P0, &[CHARIOT, names::LLANOWAR_ELVES, ISLAND])
        .actions(&[
            ME.casts(CHARIOT),
            Resolve,
            ME.names(names::LLANOWAR_ELVES),
            // Pass or play the Island: the Elves' {G} now costs {2}, so it can't pay for the
            // Elves in hand.
            ME.deciding(DecisionKind::Priority, 2),
        ]),
    Scenario::new("Skyseer's Chariot makes a named outlet's price be paid first")
        .interaction(&[names::KRARK_CLAN_IRONWORKS])
        .battlefield(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                names::KRARK_CLAN_IRONWORKS,
                props::COLORLESS_CREATURE.card,
            ],
        )
        .hand(P0, &[CHARIOT])
        .actions(&[
            ME.casts(CHARIOT),
            // The Ironworks could pay too, so the Plains are a choice.
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            ME.passes(),
            ME.names(names::KRARK_CLAN_IRONWORKS),
            ME.activates(names::KRARK_CLAN_IRONWORKS, 0),
            ME.picks(props::COLORLESS_CREATURE.card),
            ME.tapped(PLAINS, 4),
            ME.mana(ManaColor::Colorless, 2),
        ]),
    Scenario::new("Skyseer's Chariot's cost stays once a named source is sacrificed to pay it")
        .interaction(&[names::AETHER_SPELLBOMB])
        .battlefield(
            P0,
            &[
                PLAINS,
                PLAINS,
                ISLAND,
                ISLAND,
                ISLAND,
                names::AETHER_SPELLBOMB,
            ],
        )
        .hand(P0, &[CHARIOT])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.casts(CHARIOT),
            ME.passes(),
            ME.names(names::AETHER_SPELLBOMB),
            ME.activates(names::AETHER_SPELLBOMB, 1),
            ME.has(Zone::Graveyard, names::AETHER_SPELLBOMB, 1),
            ME.tapped(ISLAND, 3),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Skyseer's Chariot raises its own crew cost when it names itself")
        .battlefield(P0, &[PLAINS, PLAINS, props::VANILLA.card])
        .hand(P0, &[CHARIOT, ISLAND])
        .actions(&[
            ME.casts(CHARIOT),
            Resolve,
            ME.names(CHARIOT),
            ME.can_activate(CHARIOT, false),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (JOCKEY, WATCHED),
    (EXPERT, FROM_GRAVEYARD),
    (HIVE, THOPTERS),
    (VEHICLE, DRAWS),
    (AUTOMATON, COPIED),
    (ELF, AGAIN),
    (SCHOLAR, CHEAPER),
    (CHARIOT, DEARER),
];
