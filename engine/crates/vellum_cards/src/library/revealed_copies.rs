//! Creatures that become copies of a card revealed from the top of a library, and a creature whose
//! base power and toughness become those of the creature that made its ability trigger, as the
//! ability resolves ([CR 608.2h]): "If the effect requires information from a specific object ...
//! the effect uses the current information of that object if it’s in the public zone it was
//! expected to be in; if it’s no longer in that zone ... the effect uses the object’s last known
//! information."
//!
//! [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, GameFormat, P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const DECEIVER: &str = names::DECEIVER_OF_FORM;
const MIMIC: &str = names::ELDRAZI_MIMIC;

const BEARS: &str = props::GREEN_CREATURE.card;
const SAMBAR: &str = props::VANILLA.card;
const THOPTER: &str = props::COLORLESS_CREATURE.card;
const BLADE: &str = props::FLASH_CREATURE.card;
/// "When this creature enters, create a 0/1 colorless Eldrazi Spawn creature token."
const INVADER: &str = names::NEST_INVADER;
const SPAWN: &str = "Eldrazi Spawn Token";
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

// Some hands hold one more card that can be cast at the end: Forge's harness checks the last
// assertions of a scenario when a player next has something to do.
const COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

/// "At the beginning of combat on your turn, reveal the top card of your library. If a creature
/// card is revealed this way, you may have creatures you control other than this creature become
/// copies of that card until end of turn. You may put that card on the bottom of your library."
const REVEALED: &[Scenario] = &[
    Scenario::new("Other creatures become copies of the card that then goes to the bottom")
        .permanents(
            P0,
            &[
                Permanent::new(DECEIVER),
                Permanent::new(BEARS)
                    .counters(CounterKind::PlusOne, 1)
                    .tapped(),
            ],
        )
        .battlefield(P1, &[BEARS])
        .library(P0, &[SAMBAR, ISLAND])
        .actions(&[
            COMBAT,
            Resolve,
            ME.yes(),
            ME.yes(),
            ME.library_top(&[ISLAND, SAMBAR]),
            ME.controls(SAMBAR, 1),
            ME.pt(SAMBAR, 3, 2),
            ME.counters(SAMBAR, CounterKind::PlusOne, 1),
            ME.tapped(SAMBAR, 1),
            ME.pt(DECEIVER, 8, 8),
            THEM.controls(BEARS, 1),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.controls(SAMBAR, 0),
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("The revealed creature card may stay on top after creatures copied it")
        .battlefield(P0, &[DECEIVER, BEARS, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[BLADE])
        .library(P0, &[SAMBAR, ISLAND])
        .actions(&[
            COMBAT,
            Resolve,
            ME.yes(),
            ME.no(),
            ME.library_top(&[SAMBAR, ISLAND]),
            ME.controls(SAMBAR, 1),
        ]),
    Scenario::new("The revealed creature card may go to the bottom with no copies made")
        .battlefield(P0, &[DECEIVER, BEARS])
        .library(P0, &[SAMBAR, ISLAND])
        .actions(&[
            COMBAT,
            Resolve,
            ME.no(),
            ME.yes(),
            ME.library_top(&[ISLAND, SAMBAR]),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("A revealed land may go to the bottom and nothing copies it")
        .battlefield(P0, &[DECEIVER, BEARS])
        .library(P0, &[ISLAND, SWAMP])
        .actions(&[
            COMBAT,
            Resolve,
            ME.yes(),
            stack(0),
            ME.library_top(&[SWAMP, ISLAND]),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("An empty library reveals nothing and asks nothing")
        .battlefield(P0, &[DECEIVER, BEARS])
        .library(P0, &[])
        .actions(&[
            COMBAT,
            Resolve,
            stack(0),
            ME.controls(BEARS, 1),
            // No question is open: passing answers the priority decision.
            ME.passes(),
        ]),
    Scenario::new("A token becomes a copy without entering and stays a token")
        .interaction(&[INVADER])
        .permanents(P0, &[Permanent::new(DECEIVER), Permanent::token(SPAWN)])
        .library(P0, &[INVADER, ISLAND])
        .actions(&[
            COMBAT,
            Resolve,
            ME.yes(),
            ME.no(),
            stack(0),
            ME.token_pt(INVADER, 2, 2),
            ME.controls(SPAWN, 0),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.token_pt(SPAWN, 0, 1),
        ]),
    Scenario::new("A creature that arrives after the ability resolved is no copy")
        .battlefield(P0, &[DECEIVER, BEARS, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[BLADE])
        .library(P0, &[SAMBAR, ISLAND])
        .actions(&[
            COMBAT,
            Resolve,
            ME.yes(),
            ME.no(),
            ME.casts(BLADE),
            Resolve,
            ME.controls(SAMBAR, 1),
            ME.pt(BLADE, 3, 2),
        ]),
    // The second ability resolves though its source is a copy of Wetland Sambar by then.
    Scenario::new("Each of two Deceivers of Form makes the other a copy")
        .battlefield(P0, &[DECEIVER, DECEIVER, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[BLADE])
        .library(P0, &[SAMBAR, BEARS, ISLAND])
        .actions(&[
            COMBAT,
            Resolve,
            ME.yes(),
            ME.yes(),
            ME.controls(DECEIVER, 1),
            Resolve,
            ME.yes(),
            ME.no(),
            ME.controls(DECEIVER, 0),
            ME.controls(SAMBAR, 1),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("A creature taken from one opponent is a copy and no other opponent's is")
        .interaction(&[
            names::ACT_OF_TREASON,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .seats(3)
        .format(GameFormat::Commander)
        .at(1, P0, TurnStep::PrecombatMain)
        .command_zone(P0, &[names::ADELINE_RESPLENDENT_CATHAR])
        .command_zone(P1, &[names::URZA_LORD_HIGH_ARTIFICER])
        .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
        .battlefield(P0, &[DECEIVER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[BLADE])
        .battlefield(P2, &[BEARS])
        .hand(P0, &[names::ACT_OF_TREASON])
        .library(P0, &[SAMBAR, ISLAND])
        .actions(&[
            Player(P0).casts(names::ACT_OF_TREASON),
            Player(P0).targets(BLADE),
            Resolve,
            COMBAT,
            Resolve,
            Player(P0).yes(),
            Player(P0).yes(),
            Player(P0).pt(SAMBAR, 2, 1),
            Player(P1).controls(BLADE, 0),
            Player(P2).pt(BEARS, 2, 2),
            Player(P0).done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            Player(P1).pt(BLADE, 3, 2),
        ]),
];

/// "Whenever another colorless creature you control enters, you may have this creature's base power
/// and toughness become equal to that creature's power and toughness until end of turn."
const BORROWED: &[Scenario] = &[
    Scenario::new("Two arrivals at once each offer their own power and toughness")
        .interaction(&[names::BRILLIANT_RESTORATION, names::MEMNITE])
        .battlefield(
            P0,
            &[
                MIMIC, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS,
            ],
        )
        .graveyard(P0, &[THOPTER, names::MEMNITE])
        .hand(P0, &[names::BRILLIANT_RESTORATION])
        .actions(&[
            ME.casts(names::BRILLIANT_RESTORATION),
            Resolve,
            ME.controls(THOPTER, 1),
            ME.controls(names::MEMNITE, 1),
            // Both abilities are of the one Mimic, so its name picks either.
            ME.chooses(DecisionKind::TriggerOrder, MIMIC),
            stack(2),
            Resolve,
            ME.yes(),
            ME.pt(MIMIC, 0, 2),
            Resolve,
            ME.no(),
            ME.pt(MIMIC, 0, 2),
        ]),
    Scenario::new("Its own counter counts on top of what it borrows until the turn ends")
        .permanents(
            P0,
            &[Permanent::new(MIMIC).counters(CounterKind::PlusOne, 1)],
        )
        .hand(P0, &[THOPTER])
        .actions(&[
            ME.pt(MIMIC, 3, 2),
            ME.casts(THOPTER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.pt(MIMIC, 1, 3),
            ME.pt(THOPTER, 0, 2),
            COMBAT,
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.pt(MIMIC, 3, 2),
        ]),
    Scenario::new("A creature pumped in response lends the numbers it has on resolution")
        .interaction(&[names::BRUTE_STRENGTH])
        .battlefield(P0, &[MIMIC, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[THOPTER, THOPTER, names::BRUTE_STRENGTH])
        .actions(&[
            ME.casts(THOPTER),
            Resolve,
            ME.casts(names::BRUTE_STRENGTH),
            ME.targets(THOPTER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.pt(THOPTER, 3, 3),
            ME.pt(MIMIC, 3, 3),
        ]),
    // The thopter died as a 3/-1, and the counters keep the Mimic at 6/2.
    Scenario::new("A creature that died in response lends the negative toughness it had")
        .interaction(&[names::SPATIAL_CONTORTION, names::ANCIENT_TOMB])
        .permanents(
            P0,
            &[
                Permanent::new(MIMIC).counters(CounterKind::PlusOne, 3),
                Permanent::new(names::ANCIENT_TOMB),
            ],
        )
        .hand(P0, &[THOPTER, THOPTER, names::SPATIAL_CONTORTION])
        .actions(&[
            ME.casts(THOPTER),
            Resolve,
            ME.casts(names::SPATIAL_CONTORTION),
            ME.targets(THOPTER),
            Resolve,
            ME.controls(THOPTER, 0),
            Resolve,
            ME.yes(),
            ME.pt(MIMIC, 6, 2),
        ]),
    Scenario::new("A token sacrificed in response lends the numbers it left with")
        .interaction(&[INVADER, names::SPATIAL_CONTORTION])
        .battlefield(P0, &[MIMIC, FOREST, FOREST, FOREST])
        .battlefield(P1, &[BLADE])
        .hand(P0, &[INVADER, names::SPATIAL_CONTORTION, THOPTER])
        .actions(&[
            ME.casts(INVADER),
            Resolve,
            // The green Nest Invader is not colorless, so only its own ability triggers.
            stack(1),
            Resolve,
            stack(1),
            // Only the Spawn can pay {C}, so casting the instant sacrifices it.
            ME.casts(names::SPATIAL_CONTORTION),
            ME.targets(BLADE),
            ME.controls(SPAWN, 0),
            Resolve,
            Resolve,
            ME.yes(),
            ME.pt(MIMIC, 0, 1),
        ]),
    Scenario::new("The latest effect that sets its base numbers is the one that counts")
        .interaction(&[names::DIMINISH])
        .battlefield(P0, &[MIMIC, ISLAND])
        .hand(P0, &[THOPTER, THOPTER, THOPTER, names::DIMINISH])
        .actions(&[
            ME.casts(THOPTER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.pt(MIMIC, 0, 2),
            ME.casts(names::DIMINISH),
            ME.targets(MIMIC),
            Resolve,
            ME.pt(MIMIC, 1, 1),
            ME.casts(THOPTER),
            Resolve,
            Resolve,
            ME.yes(),
            ME.pt(MIMIC, 0, 2),
        ]),
    Scenario::new("Refusing leaves it as it was")
        .battlefield(P0, &[MIMIC])
        .hand(P0, &[THOPTER])
        .actions(&[
            ME.casts(THOPTER),
            Resolve,
            Resolve,
            ME.no(),
            ME.pt(MIMIC, 2, 1),
        ]),
    Scenario::new("A colorless creature an opponent controls does not trigger it")
        .at(1, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[MIMIC])
        .hand(P1, &[THOPTER])
        .actions(&[THEM.casts(THOPTER), Resolve, stack(0), ME.pt(MIMIC, 2, 1)]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(DECEIVER, REVEALED), (MIMIC, BORROWED)];
