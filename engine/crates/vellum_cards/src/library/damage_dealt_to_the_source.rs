//! Damage to a target that is dealt to the creature with the ability instead
//! ([`vellum_card::Rewrite::RedirectNext`] and [`vellum_card::Rewrite::DealtTo`]), and damage to a
//! creature that a player may be dealt instead ([`vellum_card::Rewrite::MayBeDealtToYou`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::names;

const DAUGHTER: &str = names::DAUGHTER_OF_AUTUMN;
const HAZDUHR: &str = names::HAZDUHR_THE_ABBOT;
const MARTYRDOM: &str = names::MARTYRDOM;
const STALKER: &str = names::SHIMIAN_NIGHT_STALKER;
const BLOOD: &str = names::BLOOD_OF_THE_MARTYR;

const LIONS: &str = names::SAVANNAH_LIONS;
const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;

/// Each activation is dealt its own amount, and the source deals the rest to the target.
const NEXT_ONE: &[Scenario] = &[
    Scenario::new("Daughter of Autumn activated twice is dealt 2 of 3 damage")
        .interaction(&[BOLT, LIONS])
        .battlefield(P0, &[DAUGHTER, PLAINS, PLAINS, MOUNTAIN])
        .battlefield(P1, &[LIONS])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(DAUGHTER, 0),
            Resolve,
            ME.activates(DAUGHTER, 0),
            Resolve,
            ME.casts(BOLT),
            ME.targets(LIONS),
            Resolve,
            THEM.has(Zone::Graveyard, LIONS, 1),
            ME.controls(DAUGHTER, 1),
        ]),
    Scenario::new("Daughter of Autumn activated three times saves the creature")
        .interaction(&[BOLT, LIONS])
        .battlefield(P0, &[DAUGHTER, PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .battlefield(P1, &[LIONS])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(DAUGHTER, 0),
            Resolve,
            ME.activates(DAUGHTER, 0),
            Resolve,
            ME.activates(DAUGHTER, 0),
            Resolve,
            ME.casts(BOLT),
            ME.targets(LIONS),
            Resolve,
            THEM.controls(LIONS, 1),
            ME.controls(DAUGHTER, 1),
        ]),
];

const SOLDIER: &str = "Soldier Token";

const NEXT_X: &[Scenario] = &[
    Scenario::new("Hazduhr the Abbot is dealt X damage instead of the creature")
        .interaction(&[BOLT, LIONS])
        .battlefield(P0, &[HAZDUHR, LIONS, PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(HAZDUHR, 0),
            ME.x(3),
            ME.targets(LIONS),
            Resolve,
            ME.casts(BOLT),
            ME.targets(LIONS),
            Resolve,
            ME.controls(LIONS, 1),
            ME.controls(HAZDUHR, 1),
        ]),
    Scenario::new("Hazduhr the Abbot still covers a token after taking less than X damage")
        .interaction(&[BOLT, names::RAISE_THE_ALARM, SOLDIER])
        .battlefield(P0, &[HAZDUHR, PLAINS, PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .permanents(P0, &[Permanent::token(SOLDIER)])
        .graveyard(P0, &[names::RAISE_THE_ALARM])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(HAZDUHR, 0),
            ME.x(4),
            ME.targets(SOLDIER),
            Resolve,
            ME.casts(BOLT),
            ME.targets(SOLDIER),
            Resolve,
            ME.controls(SOLDIER, 1),
            ME.controls(HAZDUHR, 1),
        ]),
];

/// The covered target is a player, and the creature that is dealt the damage is not a target.
const GRANTED: &[Scenario] = &[
    Scenario::new("a creature given Martyrdom's ability is dealt damage meant for you")
        .interaction(&[BOLT])
        .battlefield(P0, &[BEARS, PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .hand(P0, &[MARTYRDOM, BOLT])
        .actions(&[
            ME.casts(MARTYRDOM),
            Resolve,
            ME.activates_granted(BEARS, 0),
            ME.targets_player(ME),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(18),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Martyrdom still lets its caster activate the stolen creature")
        .interaction(&[names::ACT_OF_TREASON, BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[BEARS, PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[MARTYRDOM, BOLT])
        .hand(P1, &[names::ACT_OF_TREASON])
        .actions(&[
            THEM.casts(names::ACT_OF_TREASON),
            ME.casts(MARTYRDOM),
            Resolve,
            Resolve,
            THEM.controls(BEARS, 1),
            THEM.passes(),
            ME.activates_granted(BEARS, 0),
            ME.targets_player(ME),
            Resolve,
            THEM.passes(),
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(18),
            THEM.controls(BEARS, 1),
        ]),
];

/// Only the damage of the creature that was the target is dealt to the Night Stalker.
const ATTACKER: &[Scenario] =
    &[
        Scenario::new("Shimian Night Stalker is dealt one attacker's damage to you")
            .interaction(&[LIONS])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[STALKER, SWAMP])
            .battlefield(P1, &[BEARS, LIONS])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(BEARS),
                THEM.attacks_with(LIONS),
                ME.activates(STALKER, 0),
                ME.targets(BEARS),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
                ME.controls(STALKER, 1),
            ]),
    ];

const fn bolted(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[BOLT, LIONS])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, MOUNTAIN])
        .battlefield(P1, &[LIONS])
        .hand(P0, &[BLOOD, BOLT])
}

const TAKEN: &[Scenario] = &[
    Scenario::new("Blood of the Martyr asks for each creature before combat damage")
        .interaction(&[LIONS, names::HILL_GIANT, names::GRAY_OGRE])
        .battlefield(P0, &[BEARS, LIONS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[names::HILL_GIANT, names::GRAY_OGRE])
        .hand(P0, &[BLOOD])
        .actions(&[
            ME.casts(BLOOD),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(LIONS),
            THEM.chooses(DecisionKind::Blocker, names::HILL_GIANT),
            THEM.chooses(DecisionKind::BlockTarget, BEARS),
            THEM.chooses(DecisionKind::Blocker, names::GRAY_OGRE),
            THEM.chooses(DecisionKind::BlockTarget, LIONS),
            ME.yes(),
            ME.yes(),
            ME.yes(),
            ME.yes(),
            advance_to(1, TurnStep::EndOfCombat),
            ME.life(11),
            ME.controls(LIONS, 1),
            THEM.controls(names::GRAY_OGRE, 1),
        ]),
    bolted("the caster of Blood of the Martyr takes the damage of a creature").actions(&[
        ME.casts(BLOOD),
        Resolve,
        ME.casts(BOLT),
        ME.targets(LIONS),
        Resolve,
        ME.yes(),
        ME.life(17),
        THEM.controls(LIONS, 1),
    ]),
    bolted("the caster of Blood of the Martyr is asked before a creature is dealt damage").actions(
        &[
            ME.casts(BLOOD),
            Resolve,
            ME.casts(BOLT),
            ME.targets(LIONS),
            Resolve,
            ME.deciding(DecisionKind::YesNo, 2),
        ],
    ),
    bolted("the caster of Blood of the Martyr leaves a creature its damage").actions(&[
        ME.casts(BLOOD),
        Resolve,
        ME.casts(BOLT),
        ME.targets(LIONS),
        Resolve,
        ME.no(),
        ME.life(20),
        THEM.controls(LIONS, 0),
    ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (DAUGHTER, NEXT_ONE),
    (HAZDUHR, NEXT_X),
    (MARTYRDOM, GRANTED),
    (STALKER, ATTACKER),
    (BLOOD, TAKEN),
];
