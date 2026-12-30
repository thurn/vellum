//! Myriad ([CR 702.116](https://yawgatog.com/resources/magic-rules/#R702116)), on The Master,
//! Multiplied, on Cybermen Squadron, which gives it, and on Muddle, the Ever-Changing, and Auton
//! Soldier, which have it as part of a copy effect: "Whenever this creature attacks, for each
//! opponent other than defending player, you may create a token that's a copy of this creature
//! that's tapped and attacking that player or a planeswalker they control. If one or more tokens
//! are created this way, exile the tokens at end of combat."

use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, P2, Permanent, Scenario};
use vellum_scenario_types::{
    Action, GameFormat, ME, Pick, Player, Resolve, THEM, advance_to, stack,
};

use crate::{names, props};

const MUDDLE: &str = names::MUDDLE_THE_EVER_CHANGING;
const BEARS: &str = names::GRIZZLY_BEARS;
const RITUAL: &str = names::DARK_RITUAL;
const WALKER: &str = props::PLANESWALKER.card;

/// A game of three in which Muddle may become a copy of Grizzly Bears, tapped so that Muddle is the
/// one creature that can attack.
const POD: Scenario = Scenario::new("pod")
    .interaction(&[
        RITUAL,
        names::URZA_LORD_HIGH_ARTIFICER,
        names::ADELINE_RESPLENDENT_CATHAR,
        names::REKI_THE_HISTORY_OF_KAMIGAWA,
    ])
    .seats(3)
    .format(GameFormat::Commander)
    .command_zone(P0, &[names::URZA_LORD_HIGH_ARTIFICER])
    .command_zone(P1, &[names::ADELINE_RESPLENDENT_CATHAR])
    .command_zone(P2, &[names::REKI_THE_HISTORY_OF_KAMIGAWA])
    // Myriad asks nothing of the life of the player attacked, who has the least.
    .life(P1, 39)
    .hand(P0, &[RITUAL])
    .battlefield(P0, &[MUDDLE, names::SWAMP])
    .permanents(P0, &[Permanent::new(BEARS).tapped()]);

/// "Up to one target": one.
const ONE_TARGET: Action = ME.answers(DecisionKind::TargetCount, Pick::Number { n: 1 });
const AT_THEM: Action = ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 });

/// Muddle becomes Grizzly Bears with myriad and attacks the second player.
const SCENARIOS: &[Scenario] = &[
    POD.titled("a myriad token attacks the other opponent and is exiled at end of combat")
        .actions(&[
            ME.casts(RITUAL),
            ONE_TARGET,
            Resolve,
            ME.controls(BEARS, 2),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            AT_THEM,
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::EndOfCombat),
            stack(1),
            ME.controls(BEARS, 3),
            Resolve,
            ME.controls(BEARS, 2),
            THEM.life(37),
            Player(P2).life(38),
        ]),
    POD.titled("a declined myriad token leaves the other opponent alone")
        .actions(&[
            ME.casts(RITUAL),
            ONE_TARGET,
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            AT_THEM,
            Resolve,
            ME.no(),
            ME.controls(BEARS, 2),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(37),
            Player(P2).life(40),
        ]),
    POD.titled("a myriad token attacks a planeswalker of the other opponent")
        .battlefield(P2, &[WALKER])
        .actions(&[
            ME.casts(RITUAL),
            ONE_TARGET,
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            AT_THEM,
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::AttackTarget, WALKER),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(BEARS, 2),
            THEM.life(37),
            Player(P2).life(40),
        ]),
];

const MASTER: &str = names::THE_MASTER_MULTIPLIED;
const SQUADRON: &str = names::CYBERMEN_SQUADRON;
const AUTON: &str = names::AUTON_SOLDIER;
/// A creature with haste to copy.
const ZEALOT: &str = names::ASH_ZEALOT;

/// A game of three with no spell to cast.
const TRIO: Scenario = POD
    .interaction(&[
        names::URZA_LORD_HIGH_ARTIFICER,
        names::ADELINE_RESPLENDENT_CATHAR,
        names::REKI_THE_HISTORY_OF_KAMIGAWA,
    ])
    .hand(P0, &[])
    .permanents(P0, &[]);

/// The token stays, because its exile is a triggered ability of its controller, and so does the
/// Master beside it, because the "legend rule" doesn't apply to the token.
const MASTER_SCENARIOS: &[Scenario] = &[TRIO
    .titled("The Master's myriad token stays after end of combat")
    .battlefield(P0, &[MASTER])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(MASTER),
        AT_THEM,
        Resolve,
        ME.yes(),
        advance_to(1, TurnStep::EndOfCombat),
        stack(1),
        Resolve,
        ME.controls(MASTER, 2),
        THEM.life(35),
        Player(P2).life(36),
    ])];

/// Cybermen Squadron is a nonlegendary artifact creature, so it has myriad itself.
const SQUADRON_SCENARIOS: &[Scenario] = &[TRIO
    .titled("Cybermen Squadron gives itself myriad")
    .battlefield(P0, &[SQUADRON])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(SQUADRON),
        AT_THEM,
        Resolve,
        ME.yes(),
        advance_to(1, TurnStep::EndOfCombat),
        stack(1),
        ME.controls(SQUADRON, 2),
        Resolve,
        ME.controls(SQUADRON, 1),
        THEM.life(34),
        Player(P2).life(35),
    ])];

/// The copy isn't legendary, so the "legend rule" leaves it beside the Master. Its myriad makes a
/// token that is exiled at end of combat.
const AUTON_SCENARIOS: &[Scenario] = &[
    Scenario::new("Auton Soldier enters as a copy of a legendary creature that isn't legendary")
        .interaction(&[MASTER])
        .at(1, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                MASTER,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[AUTON])
        .actions(&[
            ME.casts(AUTON),
            Resolve,
            ME.picks_up_to(MASTER),
            ME.controls(MASTER, 2),
        ]),
    TRIO.titled("Auton Soldier's copy has myriad")
        .interaction(&[
            ZEALOT,
            names::URZA_LORD_HIGH_ARTIFICER,
            names::ADELINE_RESPLENDENT_CATHAR,
            names::REKI_THE_HISTORY_OF_KAMIGAWA,
        ])
        .battlefield(P0, &[names::ISLAND; 6])
        .permanents(P0, &[Permanent::new(ZEALOT).tapped()])
        .hand(P0, &[AUTON])
        .actions(&[
            ME.casts(AUTON),
            Resolve,
            ME.picks_up_to(ZEALOT),
            ME.controls(ZEALOT, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ZEALOT),
            AT_THEM,
            Resolve,
            ME.yes(),
            advance_to(1, TurnStep::EndOfCombat),
            stack(1),
            ME.controls(ZEALOT, 3),
            Resolve,
            ME.controls(ZEALOT, 2),
            THEM.life(37),
            Player(P2).life(38),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MUDDLE, SCENARIOS),
    (MASTER, MASTER_SCENARIOS),
    (SQUADRON, SQUADRON_SCENARIOS),
    (AUTON, AUTON_SCENARIOS),
];
