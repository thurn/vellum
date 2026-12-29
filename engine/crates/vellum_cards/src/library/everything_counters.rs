//! Omo, Queen of Vesuva: a land with an everything counter is every land type and has the mana
//! abilities of the basic ones (CR 305.7), and a nonland creature with one is every creature
//! type. The counters stay when Omo leaves, and the types go.

use vellum_engine::TurnStep;
use vellum_engine::card::Subtype;
use vellum_engine::state::CounterKind;
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Permanent, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const OMO: &str = names::OMO_QUEEN_OF_VESUVA;
const GATE: &str = names::SIMIC_GUILDGATE;
const COLOSSUS: &str = names::GATE_COLOSSUS;
const FACTORY: &str = names::MISHRAS_FACTORY;
const HEXMAGE: &str = names::VAMPIRE_HEXMAGE;
const LIONS: &str = names::SAVANNAH_LIONS;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const MURDER: &str = names::MURDER;
const EVERYTHING: CounterKind = CounterKind::Everything;

pub const COUNTED: &[Scenario] = &[
    Scenario::new("a Gate with an everything counter is every land type and pays red mana")
        .interaction(&[GATE, LIONS, BOLT])
        .battlefield(
            P0,
            &[names::ISLAND, names::ISLAND, names::ISLAND, GATE, LIONS],
        )
        .hand(P0, &[OMO, BOLT])
        .actions(&[
            ME.has_subtype(GATE, Subtype::Mountain, false),
            ME.casts(OMO),
            Resolve,
            ME.target_count(1),
            ME.targets(GATE),
            ME.target_count(1),
            ME.targets(LIONS),
            Resolve,
            ME.counters(GATE, EVERYTHING, 1),
            ME.counters(LIONS, EVERYTHING, 1),
            // It keeps its own type and gains the basic and the nonbasic ones.
            ME.has_subtype(GATE, Subtype::Gate, true),
            ME.has_subtype(GATE, Subtype::Mountain, true),
            ME.has_subtype(GATE, Subtype::Locus, true),
            ME.has_subtype(LIONS, Subtype::Cat, true),
            ME.has_subtype(LIONS, Subtype::Goblin, true),
            // Neither gains the types of the other.
            ME.has_subtype(GATE, Subtype::Goblin, false),
            ME.has_subtype(LIONS, Subtype::Locus, false),
            // An Island without a counter gains nothing.
            ME.has_subtype(names::ISLAND, Subtype::Gate, false),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.tapped(GATE, 1),
        ]),
    Scenario::new("removing the everything counter from an Island takes its other land types")
        .interaction(&[HEXMAGE])
        .permanents(
            P0,
            &[
                Permanent::new(OMO),
                Permanent::new(HEXMAGE),
                Permanent::new(names::ISLAND).counters(EVERYTHING, 1),
            ],
        )
        .actions(&[
            ME.has_subtype(names::ISLAND, Subtype::Swamp, true),
            ME.has_subtype(names::ISLAND, Subtype::Desert, true),
            ME.activates(HEXMAGE, 0),
            ME.targets(names::ISLAND),
            Resolve,
            ME.counters(names::ISLAND, EVERYTHING, 0),
            ME.has_subtype(names::ISLAND, Subtype::Island, true),
            ME.has_subtype(names::ISLAND, Subtype::Swamp, false),
            ME.has_subtype(names::ISLAND, Subtype::Desert, false),
        ]),
    Scenario::new("everything counters stay without their types once Omo dies")
        .interaction(&[GATE, LIONS, MURDER])
        .permanents(
            P0,
            &[
                Permanent::new(OMO),
                Permanent::new(GATE).counters(EVERYTHING, 1),
                Permanent::new(names::SWAMP),
                Permanent::new(names::SWAMP),
                Permanent::new(names::SWAMP),
            ],
        )
        .permanents(P1, &[Permanent::new(LIONS).counters(EVERYTHING, 1)])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.has_subtype(GATE, Subtype::Forest, true),
            THEM.has_subtype(LIONS, Subtype::Goblin, true),
            ME.casts(MURDER),
            ME.targets(OMO),
            Resolve,
            ME.controls(OMO, 0),
            ME.counters(GATE, EVERYTHING, 1),
            THEM.counters(LIONS, EVERYTHING, 1),
            ME.has_subtype(GATE, Subtype::Gate, true),
            ME.has_subtype(GATE, Subtype::Forest, false),
            THEM.has_subtype(LIONS, Subtype::Cat, true),
            THEM.has_subtype(LIONS, Subtype::Goblin, false),
        ]),
    Scenario::new("an animated land takes both counters and is every land type alone")
        .interaction(&[FACTORY])
        .battlefield(
            P0,
            &[
                FACTORY,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[OMO])
        .actions(&[
            ME.activates(FACTORY, 1),
            Resolve,
            ME.casts(OMO),
            Resolve,
            ME.target_count(1),
            ME.targets(FACTORY),
            ME.target_count(1),
            ME.targets(FACTORY),
            Resolve,
            ME.counters(FACTORY, EVERYTHING, 2),
            ME.has_subtype(FACTORY, Subtype::Gate, true),
            ME.has_subtype(FACTORY, Subtype::Plains, true),
            // "Each nonland creature": a land creature gains no creature type.
            ME.has_subtype(FACTORY, Subtype::Goblin, false),
        ]),
    Scenario::new("the land gets its counter though the target creature died in response")
        .interaction(&[GATE, LIONS, BOLT])
        .battlefield(
            P0,
            &[names::ISLAND, names::ISLAND, names::ISLAND, GATE, LIONS],
        )
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P0, &[OMO])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(OMO),
            Resolve,
            ME.target_count(1),
            ME.targets(GATE),
            ME.target_count(1),
            ME.targets(LIONS),
            THEM.casts(BOLT),
            THEM.targets(LIONS),
            // The trigger is still on the stack under the spell.
            ME.counters(GATE, EVERYTHING, 0),
            Resolve,
            ME.controls(LIONS, 0),
            ME.counters(GATE, EVERYTHING, 1),
            ME.has_subtype(GATE, Subtype::Plains, true),
        ]),
    Scenario::new("a stolen Omo still gives types to each player's permanents")
        .interaction(&[GATE, LIONS, names::ACT_OF_TREASON])
        .permanents(
            P0,
            &[
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(names::MOUNTAIN),
                Permanent::new(LIONS),
            ],
        )
        .permanents(
            P1,
            &[
                Permanent::new(OMO),
                Permanent::new(GATE).counters(EVERYTHING, 1),
            ],
        )
        .hand(P0, &[names::ACT_OF_TREASON])
        .actions(&[
            ME.casts(names::ACT_OF_TREASON),
            ME.targets(OMO),
            Resolve,
            THEM.has_subtype(GATE, Subtype::Mountain, true),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // The attack trigger is its new controller's, and either target may be left out.
            ME.attacks_with(OMO),
            ME.done_attacking(),
            ME.target_count(0),
            ME.target_count(1),
            ME.targets(LIONS),
            Resolve,
            ME.counters(LIONS, EVERYTHING, 1),
            ME.has_subtype(LIONS, Subtype::Goblin, true),
            THEM.counters(GATE, EVERYTHING, 1),
        ]),
    Scenario::new("a land Blood Moon makes a Mountain is every land type under a later Omo")
        .interaction(&[GATE, names::BLOOD_MOON])
        .battlefield(
            P0,
            &[
                names::BLOOD_MOON,
                GATE,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[OMO])
        .actions(&[
            ME.has_subtype(GATE, Subtype::Gate, false),
            ME.casts(OMO),
            Resolve,
            ME.target_count(1),
            ME.targets(GATE),
            ME.target_count(0),
            Resolve,
            ME.has_subtype(GATE, Subtype::Mountain, true),
            ME.has_subtype(GATE, Subtype::Gate, true),
            ME.has_subtype(GATE, Subtype::Plains, true),
        ]),
];

/// Two opponents' permanents take the counters, and each gains the types where it is.
pub const AT_THREE_SEATS: &[Scenario] = &[POD
    .titled("Omo's counters give types to a land and a creature of two different opponents")
    .interaction(&[ADELINE, URZA, REKI, GATE])
    .battlefield(P0, &[names::ISLAND, names::ISLAND, names::ISLAND])
    .battlefield(P1, &[GATE])
    .battlefield(P2, &[BEARS])
    .hand(P0, &[OMO])
    .actions(&[
        ME.casts(OMO),
        Resolve,
        ME.target_count(1),
        ME.targets(GATE),
        ME.target_count(1),
        ME.targets(BEARS),
        Resolve,
        Player(P1).counters(GATE, EVERYTHING, 1),
        Player(P1).has_subtype(GATE, Subtype::Cave, true),
        Player(P1).has_subtype(GATE, Subtype::Swamp, true),
        Player(P2).counters(BEARS, EVERYTHING, 1),
        Player(P2).has_subtype(BEARS, Subtype::Goblin, true),
        Player(P2).has_subtype(BEARS, Subtype::Swamp, false),
    ])];

/// Gate Colossus costs {1} less for each Gate its caster controls: an Island is one with the
/// counter.
pub const COUNTED_AS_GATES: &[Scenario] =
    &[
        Scenario::new(
            "an Island with an everything counter is a Gate for Gate Colossus's affinity",
        )
        .interaction(&[COLOSSUS])
        .permanents(
            P0,
            &[
                Permanent::new(OMO),
                Permanent::new(names::ISLAND).counters(EVERYTHING, 1),
                Permanent::new(names::ISLAND).counters(EVERYTHING, 1),
                Permanent::new(names::ISLAND).counters(EVERYTHING, 1),
                Permanent::new(names::ISLAND).counters(EVERYTHING, 1),
            ],
        )
        .hand(P0, &[COLOSSUS])
        .actions(&[
            ME.casts(COLOSSUS),
            Resolve,
            ME.controls(COLOSSUS, 1),
            ME.tapped(names::ISLAND, 4),
        ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (OMO, COUNTED),
    (OMO, AT_THREE_SEATS),
    (OMO, COUNTED_AS_GATES),
];
