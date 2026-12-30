//! "Triggered abilities you control can't cause you to sacrifice or exile creature tokens you
//! control" ([`vellum_card::Governed::ProtectTokensFromOwnTriggers`]), and the "legend rule" that
//! doesn't apply to creature tokens alone, on The Master, Multiplied. See
//! [CR 101.2](https://yawgatog.com/resources/magic-rules/#R1012): "When a rule or effect allows or
//! directs something to happen, and another effect states that it can't happen, the "can't" effect
//! takes precedence."

use vellum_engine::DecisionKind;
use vellum_scenario::Action;
use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, TurnStep, Zone};
use vellum_scenario_types::{Permanent, Pick, advance_to};

use crate::{names, props};

const MASTER: &str = names::THE_MASTER_MULTIPLIED;
const KIKI: &str = names::KIKI_JIKI_MIRROR_BREAKER;
const TWINFLAME: &str = names::TWINFLAME;
const BOMBARDMENT: &str = names::GOBLIN_BOMBARDMENT;
const LICHS_MASTERY: &str = names::LICHS_MASTERY;
const BOLT: &str = names::LIGHTNING_BOLT;
const EDICT: &str = names::DIABOLIC_EDICT;
const BEAR: &str = props::VANILLA.card;
/// The card of the setup that makes the token.
const RAISE_THE_ALARM: &str = names::RAISE_THE_ALARM;
const SOLDIER: &str = "Soldier Token";

/// "Any number of target creatures": one.
const ONE_TARGET: Action = ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 });

const TWINFLAME_BOARD: Scenario = Scenario::new("twinflame")
    .interaction(&[TWINFLAME])
    .at(1, P0, TurnStep::PostcombatMain)
    .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
    .hand(P0, &[TWINFLAME]);

const SCENARIOS: &[Scenario] = &[
    TWINFLAME_BOARD
        .titled("The Master keeps a token from the delayed trigger of its controller's spell")
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, MASTER, BEAR])
        .actions(&[
            ME.casts(TWINFLAME),
            ONE_TARGET,
            ME.targets(BEAR),
            Resolve,
            ME.controls(BEAR, 2),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(BEAR, 2),
        ]),
    TWINFLAME_BOARD
        .titled("The Master and a token copy of it both stay")
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, MASTER])
        .actions(&[
            ME.casts(TWINFLAME),
            ONE_TARGET,
            Resolve,
            ME.controls(MASTER, 2),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(MASTER, 2),
        ]),
    TWINFLAME_BOARD
        .titled("An opponent's Master does not keep a token from your trigger")
        .battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN, BEAR])
        .battlefield(P1, &[MASTER])
        .actions(&[
            ME.casts(TWINFLAME),
            ONE_TARGET,
            Resolve,
            ME.controls(BEAR, 2),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(BEAR, 1),
        ]),
    Scenario::new("The legend rule still applies to two cards of The Master")
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(
            P0,
            &[
                MASTER,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[MASTER])
        .actions(&[
            ME.casts(MASTER),
            Resolve,
            ME.picks(MASTER),
            ME.controls(MASTER, 1),
            ME.has(Zone::Graveyard, MASTER, 1),
        ]),
    Scenario::new("The Master keeps Kiki-Jiki's token from being sacrificed")
        .interaction(&[KIKI])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[MASTER, KIKI, BEAR])
        .actions(&[
            ME.activates(KIKI, 0),
            Resolve,
            ME.controls(BEAR, 2),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(BEAR, 2),
        ]),
    Scenario::new("The Master keeps a token from a trigger that exiles one of your objects")
        .interaction(&[LICHS_MASTERY, BOLT, RAISE_THE_ALARM])
        .graveyard(P1, &[RAISE_THE_ALARM])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[MASTER, LICHS_MASTERY, names::MOUNTAIN])
        .permanents(P0, &[Permanent::token(SOLDIER)])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            Resolve,
            ME.picks(BOLT),
            ME.picks(names::MOUNTAIN),
            ME.picks(MASTER),
            ME.controls(SOLDIER, 1),
        ]),
    Scenario::new("The Master's controller may sacrifice a token to pay a cost")
        .interaction(&[BOMBARDMENT, RAISE_THE_ALARM])
        .graveyard(P1, &[RAISE_THE_ALARM])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[MASTER, BOMBARDMENT])
        .permanents(P0, &[Permanent::token(SOLDIER)])
        .actions(&[
            ME.activates(BOMBARDMENT, 0),
            ME.targets_player(THEM),
            ME.picks(SOLDIER),
            Resolve,
            ME.controls(SOLDIER, 0),
            THEM.life(19),
        ]),
    Scenario::new("The Master does not keep a token from an opponent's spell")
        .interaction(&[EDICT, RAISE_THE_ALARM])
        .graveyard(P1, &[RAISE_THE_ALARM])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(P0, &[names::SWAMP, names::SWAMP])
        .hand(P0, &[EDICT])
        .battlefield(P1, &[MASTER])
        .permanents(P1, &[Permanent::token(SOLDIER)])
        .actions(&[
            ME.casts(EDICT),
            ME.targets_player(THEM),
            Resolve,
            THEM.picks(SOLDIER),
            THEM.controls(SOLDIER, 0),
            THEM.controls(MASTER, 1),
            THEM.has(Zone::Graveyard, MASTER, 0),
        ]),
];

/// Each card's scenarios, which the oracles play as that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(MASTER, SCENARIOS)];
