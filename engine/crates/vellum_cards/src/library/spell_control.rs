//! Gaining control of a spell on the stack: Invert Polarity, on a coin flip won, takes a
//! creature spell or a spell with a target, and counters on a flip lost.

use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, TurnStep, Zone};
use vellum_scenario::{GameFormat, P2};
use vellum_scenario_types::Player;

use crate::{names, props};

const INVERT: &str = names::INVERT_POLARITY;
const BOLT: &str = names::LIGHTNING_BOLT;
/// A 4/3 that enters with two -1/-1 counters if its controller cast it from their hand.
const PLAYTHING: &str = names::PATCHED_PLAYTHING;
const ADELINE: &str = names::ADELINE_RESPLENDENT_CATHAR;
const URZA: &str = names::URZA_LORD_HIGH_ARTIFICER;
const REKI: &str = names::REKI_THE_HISTORY_OF_KAMIGAWA;
const SAMBAR: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;

/// A seed whose first coin flip is won.
pub(super) const WON_SEED: u64 = 0;
/// A seed whose first two coin flips are won.
const WON_TWICE_SEED: u64 = 1;
/// A seed whose first coin flip is lost.
const LOST_SEED: u64 = 2;

/// The opponent casts Grizzly Bears, which P0 answers with Invert Polarity.
const BEARS_SPELL: Scenario = Scenario::new("a creature spell")
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[names::ISLAND, names::ISLAND, names::MOUNTAIN])
    .hand(P0, &[INVERT])
    .battlefield(P1, &[names::FOREST, names::FOREST])
    .hand(P1, &[BEARS]);

/// Three players on the turn of the second, who casts a creature. The third has 3 life and Invert
/// Polarity, and the first can deal that much damage.
const POD: Scenario = Scenario::new("three players")
    .interaction(&[BOLT, ADELINE, URZA, REKI])
    .seats(3)
    .format(GameFormat::Commander)
    .at(2, P1, TurnStep::PrecombatMain)
    .command_zone(P0, &[ADELINE])
    .command_zone(P1, &[URZA])
    .command_zone(P2, &[REKI])
    .life(P2, 3)
    .battlefield(P2, &[names::ISLAND, names::ISLAND, names::MOUNTAIN])
    .hand(P2, &[INVERT])
    .battlefield(P1, &[names::FOREST, names::FOREST])
    .hand(P1, &[BEARS]);

pub const SCENARIOS: &[Scenario] = &[
    // A permanent spell enters under the control of the spell's controller (CR 608.3a).
    BEARS_SPELL
        .titled("a creature spell taken on a won flip enters under the taker's control")
        .seed(WON_SEED)
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(INVERT),
            ME.controls(BEARS, 1),
            THEM.controls(BEARS, 0),
        ]),
    BEARS_SPELL
        .titled("a lost flip counters the spell")
        .seed(LOST_SEED)
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(INVERT),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(BEARS, 0),
            ME.controls(BEARS, 0),
        ]),
    // The new controller chooses the new target, and the card still goes to its owner's
    // graveyard (CR 608.2n).
    Scenario::new("a spell taken is retargeted and goes to its owner's graveyard")
        .interaction(&[BOLT])
        .seed(WON_SEED)
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::MOUNTAIN, SAMBAR])
        .hand(P0, &[INVERT])
        .battlefield(P1, &[names::MOUNTAIN, BEARS])
        .hand(P1, &[BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(SAMBAR),
            ME.casts(INVERT),
            Resolve,
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.controls(SAMBAR, 1),
            THEM.has(Zone::Graveyard, BOLT, 1),
            ME.has(Zone::Graveyard, BOLT, 0),
        ]),
    // Its new controller did not cast it, so "if you cast it from your hand" is false of the
    // permanent, and it enters with none of the counters that would ask for.
    Scenario::new("a creature spell taken was not cast from its controller's hand")
        .interaction(&[PLAYTHING])
        .seed(WON_SEED)
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[names::ISLAND, names::ISLAND, names::MOUNTAIN])
        .hand(P0, &[INVERT])
        .battlefield(P1, &[names::PLAINS, names::PLAINS, names::PLAINS])
        .hand(P1, &[PLAYTHING])
        .actions(&[
            THEM.casts(PLAYTHING),
            ME.casts(INVERT),
            ME.controls(PLAYTHING, 1),
            ME.pt(PLAYTHING, 4, 3),
        ]),
    // CR 800.4a: the taker's control of the spell ends as they leave the game, so it goes back
    // to the player who cast it instead of being exiled.
    POD.titled("a spell goes back as the player who took it leaves the game")
        .seed(WON_SEED)
        .battlefield(P0, &[names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            Player(P1).casts(BEARS),
            Player(P2).casts(INVERT),
            Resolve,
            Player(P1).passes(),
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P2)),
            Resolve,
            Player(P1).controls(BEARS, 1),
        ]),
    // Only the leaving player's control ends, so the spell goes to who took it before them.
    POD.titled("a spell taken twice goes back to the first who took it")
        .seed(WON_TWICE_SEED)
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[INVERT, BOLT])
        .actions(&[
            Player(P1).casts(BEARS),
            Player(P2).passes(),
            Player(P0).casts(INVERT),
            Resolve,
            Player(P1).passes(),
            Player(P2).casts(INVERT),
            Resolve,
            Player(P1).passes(),
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P2)),
            Resolve,
            Player(P0).controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(INVERT, SCENARIOS)];
