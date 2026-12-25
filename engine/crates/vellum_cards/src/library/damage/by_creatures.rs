//! "Prevent all damage that would be dealt to you and creatures you control this turn by
//! creatures" ([`vellum_card::Prevention::AllFromSources`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

pub const INTERFERENCE: &str = names::EERIE_INTERFERENCE;
const SORCERER: &str = names::PRODIGAL_SORCERER;
const FANATIC: &str = names::MOGG_FANATIC;
const ELVES: &str = names::LLANOWAR_ELVES;
const BEARS: &str = names::GRIZZLY_BEARS;
const SHOCK: &str = names::SHOCK;
const PUNK: &str = names::SPIDER_PUNK;
const BLOCKER: &str = props::VANILLA.card;
const WALKER: &str = props::PLANESWALKER.card;
const PLAINS: &str = names::PLAINS;
const FOREST: &str = names::FOREST;
const MOUNTAIN: &str = names::MOUNTAIN;
const LIBRARY: [&str; 3] = [names::ISLAND; 3];

/// No source is chosen, and both filters are read as damage would be dealt ([CR 611.2c]): the
/// effect "can affect objects that weren't affected when that continuous effect began." A
/// creature that was sacrificed to deal its damage was a creature as it last existed. The player
/// who is protected has a Mogg Fanatic to respond with, so that each game asks them before the
/// damage is dealt.
///
/// [CR 611.2c]: https://yawgatog.com/resources/magic-rules/#R6112c
pub const PREVENTED_FROM_CREATURES: &[Scenario] = &[
    Scenario::new("Eerie Interference stops creatures' damage to you and to a later creature")
        .interaction(&[SORCERER, FANATIC, ELVES])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, FOREST, FANATIC])
        .battlefield(P1, &[SORCERER, FANATIC])
        .hand(P0, &[INTERFERENCE, ELVES])
        .actions(&[
            ME.casts(INTERFERENCE),
            Resolve,
            ME.casts(ELVES),
            Resolve,
            ME.passes(),
            THEM.activates(SORCERER, 0),
            THEM.targets(ELVES),
            Resolve,
            ME.controls(ELVES, 1),
            ME.passes(),
            THEM.activates(FANATIC, 0),
            THEM.targets_player(ME),
            Resolve,
            THEM.has(Zone::Graveyard, FANATIC, 1),
            ME.life(20),
        ]),
    Scenario::new("Eerie Interference lets an instant's damage through")
        .interaction(&[SHOCK, FANATIC])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, FANATIC])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P0, &[INTERFERENCE])
        .hand(P1, &[SHOCK])
        .actions(&[
            ME.casts(INTERFERENCE),
            Resolve,
            ME.passes(),
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            ME.life(18),
        ]),
    Scenario::new(
        "Eerie Interference stops a blocker's damage to your attacker, not the attacker's own",
    )
    .battlefield(P0, &[PLAINS, PLAINS, PLAINS, BEARS])
    .battlefield(P1, &[BLOCKER])
    .hand(P0, &[INTERFERENCE])
    .actions(&[
        ME.casts(INTERFERENCE),
        Resolve,
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEARS),
        THEM.chooses(DecisionKind::Blocker, BLOCKER),
        advance_to(1, TurnStep::PostcombatMain),
        ME.controls(BEARS, 1),
        THEM.controls(BLOCKER, 0),
    ]),
    Scenario::new("Eerie Interference leaves a planeswalker unprotected")
        .interaction(&[SORCERER, FANATIC])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, WALKER, FANATIC])
        .battlefield(P1, &[SORCERER])
        .hand(P0, &[INTERFERENCE])
        .actions(&[
            ME.casts(INTERFERENCE),
            Resolve,
            ME.passes(),
            THEM.activates(SORCERER, 0),
            THEM.targets(WALKER),
            Resolve,
            ME.has_loyalty(WALKER, 2),
        ]),
    Scenario::new("Eerie Interference ends with the turn")
        .interaction(&[SORCERER, FANATIC])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, FANATIC])
        .battlefield(P1, &[SORCERER])
        .hand(P0, &[INTERFERENCE])
        .library(P0, &LIBRARY)
        .library(P1, &LIBRARY)
        .actions(&[
            ME.casts(INTERFERENCE),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.activates(SORCERER, 0),
            THEM.targets_player(ME),
            Resolve,
            ME.life(19),
        ]),
    Scenario::new("Eerie Interference can't stop damage that can't be prevented")
        .interaction(&[SORCERER, PUNK])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[SORCERER, PUNK])
        .hand(P0, &[INTERFERENCE])
        .actions(&[
            ME.casts(INTERFERENCE),
            Resolve,
            ME.passes(),
            THEM.activates(SORCERER, 0),
            THEM.targets_player(ME),
            ME.life(19),
        ]),
];
