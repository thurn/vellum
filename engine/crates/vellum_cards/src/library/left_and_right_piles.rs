//! Creatures divided into a "left" and a "right" pile for one combat, and attackers that only the
//! creatures of one of them may block ([`vellum_card::LeftRight`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA, attacks};
use crate::names;

const RIVER: &str = names::RAGING_RIVER;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const ANGEL: &str = names::SERRA_ANGEL;
const SPIDER: &str = names::GIANT_SPIDER;
/// A 2/2 with flash.
const LATE: &str = names::ASHCOAT_BEAR;
const FOREST: &str = names::FOREST;
const LIONS: &str = names::SAVANNAH_LIONS;
const DREADMAW: &str = names::COLOSSAL_DREADMAW;
const THIRD: Player = Player(P2);

/// `player` chooses "left" for the attacker the question is about.
const fn left(player: Player) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n: 0 })
}

/// `player` chooses "right" for the attacker the question is about.
const fn right(player: Player) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n: 1 })
}

const DIVIDED: &[Scenario] = &[
    Scenario::new("Raging River lets only the chosen pile and flyers block")
        .battlefield(P0, &[RIVER, BEARS])
        .battlefield(P1, &[GIANT, SPIDER, ANGEL])
        .actions(&[
            ME.attacks_with(BEARS),
            Resolve,
            // The Angel has flying, so it is in no pile.
            THEM.deciding(DecisionKind::ChooseUpTo, 3),
            THEM.picks_up_to(GIANT),
            THEM.done_picking(),
            left(ME),
            // The Giant, the Angel, or nobody.
            THEM.deciding(DecisionKind::Blocker, 3),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("Raging River's empty left pile leaves no creature without flying to block")
        .battlefield(P0, &[RIVER, BEARS])
        .battlefield(P1, &[GIANT, SPIDER])
        .actions(&[
            ME.attacks_with(BEARS),
            Resolve,
            THEM.done_picking(),
            left(ME),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("Raging River's controller chooses a pile for each attacker")
        .battlefield(P0, &[RIVER, BEARS, GIANT])
        .battlefield(P1, &[SPIDER])
        .actions(&[
            ME.attacks_with(BEARS),
            ME.attacks_with(GIANT),
            Resolve,
            THEM.done_picking(),
            left(ME),
            right(ME),
            THEM.chooses(DecisionKind::Blocker, SPIDER),
            advance_to(1, TurnStep::PostcombatMain),
            // The Spider could block only the Giant, so the Bears dealt damage.
            THEM.life(18),
        ]),
    Scenario::new("Raging River skips division when the defender has only a flyer")
        .battlefield(P0, &[RIVER, BEARS])
        .battlefield(P1, &[ANGEL])
        .actions(&[
            ME.attacks_with(BEARS),
            Resolve,
            ME.passes(),
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.chooses(DecisionKind::Blocker, ANGEL),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, BEARS, 1),
            THEM.life(20),
        ]),
    Scenario::new("Raging River divides a crowded row of twelve creatures")
        .battlefield(P0, &[RIVER, LIONS])
        .battlefield(
            P1,
            &[
                BEARS, BEARS, BEARS, BEARS, BEARS, BEARS, BEARS, BEARS, BEARS, BEARS, SPIDER, GIANT,
            ],
        )
        .actions(&[
            ME.attacks_with(LIONS),
            Resolve,
            THEM.picks_up_to(GIANT),
            THEM.done_picking(),
            left(ME),
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, LIONS, 1),
            THEM.life(20),
        ]),
    POD.titled("Raging River shows each attacker the piles of its own defender")
        .interaction(&[ADELINE, URZA, REKI])
        .battlefield(P0, &[RIVER, BEARS, LIONS])
        .battlefield(P1, &[GIANT, SPIDER])
        .battlefield(P2, &[DREADMAW])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            attacks(ME, THEM),
            ME.attacks_with(LIONS),
            attacks(ME, THIRD),
            Resolve,
            THEM.picks_up_to(GIANT),
            THEM.done_picking(),
            THIRD.picks_up_to(DREADMAW),
            left(ME),
            left(ME),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            THIRD.chooses(DecisionKind::Blocker, DREADMAW),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.has(Zone::Graveyard, LIONS, 1),
        ]),
    Scenario::new("A creature that enters after Raging River's piles are made can't block")
        .interaction(&[LATE])
        .battlefield(P0, &[RIVER, BEARS])
        .battlefield(P1, &[GIANT, FOREST, FOREST])
        .hand(P1, &[LATE])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.passes(),
            ME.attacks_with(BEARS),
            Resolve,
            THEM.done_picking(),
            right(ME),
            // It resolves with nobody able to respond.
            THEM.casts(LATE),
            // The Giant, or nobody.
            THEM.deciding(DecisionKind::Blocker, 2),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.controls(LATE, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Any creature can block an attacker that arrives after Raging River's piles")
        .interaction(&[ADELINE])
        .battlefield(P0, &[RIVER, ADELINE])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.attacks_with(ADELINE),
            ME.chooses(DecisionKind::TriggerOrder, ADELINE),
            Resolve,
            THEM.done_picking(),
            left(ME),
            Resolve,
            ME.passes(),
            // Only the Human can be blocked: the Giant is in the right pile.
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls("Human Token", 0),
            // Adeline's power is the number of creatures her controller controls, 2.
            THEM.life(18),
        ]),
];

/// The scenarios of each card, by its name.
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(RIVER, DIVIDED)];
