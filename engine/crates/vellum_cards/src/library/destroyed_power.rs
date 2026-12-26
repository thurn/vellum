//! "Destroy all creatures target opponent controls. [This] deals damage to that player equal to
//! their total power" ([`vellum_card::KeywordEffect::DestroyThenDamageByPower`]), and the damage
//! that a target opponent, a planeswalker or a creature an opponent controls names. A creature that
//! left counts with the power it last had, and one that stayed with its power now
//! ([CR 608.2h](https://yawgatog.com/resources/magic-rules/#R6082h)).

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, wins};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const ANGRATH: &str = names::ANGRATH_MINOTAUR_PIRATE;
const MUTINY: &str = names::MUTINY;
/// Loyalty 3.
const JACE: &str = names::JACE_BELEREN;
const SAMBAR: &str = props::VANILLA.card;
const BEARS: &str = names::GRIZZLY_BEARS;
const ANGEL: &str = names::SERRA_ANGEL;
/// A 2/3 with "Other artifact creatures you control get +1/+1."
const CHIEF: &str = names::CHIEF_OF_THE_FOUNDRY;
/// An indestructible 0/1.
const MYR: &str = names::DARKSTEEL_MYR;
/// A 0/2.
const THOPTER: &str = names::ORNITHOPTER;
/// A -1/3.
const RUMBLER: &str = names::CHAR_RUMBLER;
/// An indestructible 5/6 that is a creature while its controller's devotion to white is five.
const HELIOD: &str = names::HELIOD_GOD_OF_THE_SUN;
const SKELETONS: &str = names::DRUDGE_SKELETONS;
const CUTTHROAT: &str = names::ZULAPORT_CUTTHROAT;
const ALARM: &str = names::RAISE_THE_ALARM;
const UNSUMMON: &str = names::UNSUMMON;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;

const PLUS: u8 = 0;
/// With one opponent, its target is chosen without a question.
const ULTIMATE: u8 = 2;

const READY: Scenario = Scenario::new("ready").permanents(
    P0,
    &[
        Permanent::new(ANGRATH).counters(CounterKind::Loyalty, 11),
        Permanent::new(SAMBAR),
    ],
);

const TOTALS: &[Scenario] = &[
    // The Chief has power 2, the Ornithopter had 1 beside it, and the Myr that stays has 0
    // without it. Angrath has no loyalty left, so the source of the damage is gone by then.
    READY
        .titled("A survivor counts with the power it has once its lord is destroyed")
        .interaction(&[CHIEF, MYR])
        .battlefield(P1, &[CHIEF, MYR, THOPTER])
        .actions(&[
            ME.activates(ANGRATH, ULTIMATE),
            ME.has(Zone::Graveyard, ANGRATH, 1),
            Resolve,
            THEM.life(17),
            THEM.has(Zone::Graveyard, CHIEF, 1),
            THEM.has(Zone::Graveyard, THOPTER, 1),
            THEM.controls(MYR, 1),
            ME.controls(SAMBAR, 1),
            ME.life(20),
        ]),
    // Without the two Angels its devotion to white is 1, so Heliod is no longer a creature.
    READY
        .titled("A survivor that is no longer a creature adds no power")
        .interaction(&[HELIOD, ANGEL])
        .battlefield(P1, &[HELIOD, ANGEL, ANGEL])
        .actions(&[
            THEM.creature(HELIOD, true),
            ME.activates(ANGRATH, ULTIMATE),
            Resolve,
            THEM.life(12),
            THEM.has(Zone::Graveyard, ANGEL, 2),
            THEM.creature(HELIOD, false),
        ]),
    READY
        .titled("A creature with power below zero lowers the total power")
        .interaction(&[RUMBLER])
        .battlefield(P1, &[RUMBLER, BEARS])
        .actions(&[
            ME.activates(ANGRATH, ULTIMATE),
            Resolve,
            THEM.life(19),
            THEM.has(Zone::Graveyard, RUMBLER, 1),
            THEM.has(Zone::Graveyard, BEARS, 1),
        ]),
    READY
        .titled("A total power below zero deals no damage")
        .interaction(&[RUMBLER])
        .battlefield(P1, &[RUMBLER])
        .actions(&[
            ME.activates(ANGRATH, ULTIMATE),
            Resolve,
            THEM.life(20),
            THEM.has(Zone::Graveyard, RUMBLER, 1),
        ]),
    READY
        .titled("A regenerated creature stays and its power still counts")
        .interaction(&[SKELETONS])
        .battlefield(P1, &[SKELETONS, names::SWAMP])
        .actions(&[
            ME.activates(ANGRATH, ULTIMATE),
            THEM.activates(SKELETONS, 0),
            Resolve,
            THEM.life(19),
            THEM.controls(SKELETONS, 1),
        ]),
    READY
        .titled("Each token of a group counts with its own power")
        .interaction(&[ALARM])
        .battlefield(P1, &[names::PLAINS, names::PLAINS])
        .hand(P1, &[ALARM])
        .actions(&[
            ME.activates(ANGRATH, ULTIMATE),
            THEM.casts(ALARM),
            Resolve,
            THEM.life(18),
            THEM.controls("Soldier Token", 0),
        ]),
    READY
        .titled("The damage comes before what triggers on the deaths")
        .interaction(&[CUTTHROAT])
        .life(P1, 1)
        .battlefield(P1, &[CUTTHROAT])
        .actions(&[ME.activates(ANGRATH, ULTIMATE), Resolve, wins(ME)]),
];

const TEAMS: &[Scenario] = &[
    READY
        .titled("Angrath deals damage to an opponent and each creature they control")
        .interaction(&[JACE, names::LLANOWAR_ELVES])
        .battlefield(P1, &[JACE, names::LLANOWAR_ELVES, BEARS])
        .actions(&[
            ME.activates(ANGRATH, PLUS),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(19),
            THEM.has(Zone::Graveyard, names::LLANOWAR_ELVES, 1),
            THEM.controls(BEARS, 1),
            THEM.has_loyalty(JACE, 3),
            ME.has_loyalty(ANGRATH, 13),
        ]),
    READY
        .titled("Your own planeswalker as the target has your creatures dealt the damage")
        .interaction(&[JACE, names::LLANOWAR_ELVES])
        .battlefield(P0, &[JACE, names::LLANOWAR_ELVES])
        .battlefield(P1, &[names::LLANOWAR_ELVES])
        .actions(&[
            ME.activates(ANGRATH, PLUS),
            ME.targets(JACE),
            Resolve,
            ME.has_loyalty(JACE, 2),
            ME.has(Zone::Graveyard, names::LLANOWAR_ELVES, 1),
            THEM.controls(names::LLANOWAR_ELVES, 1),
            ME.life(20),
            THEM.life(20),
        ]),
];

const THREE_SEATS: &[Scenario] = &[POD
    .titled("Angrath destroys the creatures of the opponent he targeted alone")
    .interaction(&[ADELINE, URZA, REKI])
    .permanents(
        P0,
        &[
            Permanent::new(ANGRATH).counters(CounterKind::Loyalty, 12),
            Permanent::new(SAMBAR),
        ],
    )
    .battlefield(P1, &[ANGEL])
    .battlefield(P2, &[BEARS])
    .actions(&[
        Player(P0).activates(ANGRATH, ULTIMATE),
        Player(P0).targets_player(Player(P2)),
        Resolve,
        Player(P2).life(38),
        Player(P2).has(Zone::Graveyard, BEARS, 1),
        Player(P1).controls(ANGEL, 1),
        Player(P1).life(40),
        Player(P0).controls(SAMBAR, 1),
    ])];

const BITES: &[Scenario] = &[
    Scenario::new("The first creature of an opponent deals its power to the second")
        .interaction(&[ANGEL])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[MUTINY])
        .battlefield(P1, &[ANGEL, BEARS])
        .actions(&[
            ME.casts(MUTINY),
            ME.targets(BEARS),
            Resolve,
            THEM.controls(ANGEL, 1),
            THEM.controls(BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("No creature is dealt damage once the one that would deal it has left")
        .interaction(&[ANGEL, UNSUMMON])
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[MUTINY])
        .battlefield(P1, &[ANGEL, BEARS, ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(MUTINY),
            ME.targets(ANGEL),
            THEM.casts(UNSUMMON),
            THEM.targets(ANGEL),
            Resolve,
            THEM.has(Zone::Hand, ANGEL, 1),
            THEM.controls(BEARS, 1),
        ]),
];

const BITES_AT_THREE: &[Scenario] = &[
    // P1's one creature has no other beside it, so only P2's two are offered.
    POD.titled("Both creatures of a bite are of the same opponent")
        .interaction(&[ADELINE, URZA, REKI, ANGEL])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[MOUNTAIN])
        .hand(P0, &[MUTINY])
        .battlefield(P1, &[SAMBAR])
        .battlefield(P2, &[ANGEL, BEARS])
        .actions(&[
            Player(P0).casts(MUTINY),
            Player(P0).deciding(DecisionKind::Target, 2),
            Player(P0).targets(ANGEL),
            Resolve,
            Player(P2).has(Zone::Graveyard, BEARS, 1),
            Player(P2).controls(ANGEL, 1),
            Player(P1).controls(SAMBAR, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ANGRATH, TOTALS),
    (ANGRATH, TEAMS),
    (ANGRATH, THREE_SEATS),
    (MUTINY, BITES),
    (MUTINY, BITES_AT_THREE),
];
