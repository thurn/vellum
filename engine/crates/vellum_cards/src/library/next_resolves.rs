//! The next spell a player casts goes to their hand as it resolves, and instant and sorcery spells
//! with lifelink, as Soulfire Grand Master says both.

use vellum_engine::Zone;
use vellum_engine::card::{Castings, FaceIx};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{Action, ME, Player, Resolve, THEM};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

/// "Lifelink. Instant and sorcery spells you control have lifelink. {2}{U/R}{U/R}: The next time
/// you cast an instant or sorcery spell from your hand this turn, put that card into your hand
/// instead of into your graveyard as it resolves."
const MASTER: &str = names::SOULFIRE_GRAND_MASTER;
const BOLT: &str = names::LIGHTNING_BOLT;
const SHOCK: &str = names::SHOCK;
/// {1}{U}, draw a card, with flashback {2}{U}.
const THINK: &str = names::THINK_TWICE;
/// {1}{G}: a creature you control deals damage equal to its power to a creature you don't control.
const BITE: &str = names::RABID_BITE;
/// {R}{R}: copy target instant or sorcery spell.
const REVERBERATE: &str = names::REVERBERATE;
const COUNTER: &str = names::COUNTERSPELL;
const REST: &str = names::REST_IN_PEACE;
/// {1}{G}, a 2/2.
const BEARS: &str = names::GRIZZLY_BEARS;
const MOUNTAIN: &str = names::MOUNTAIN;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;

/// The Master with five Mountains, for its ability and one Lightning Bolt in hand.
const ONE_BOLT: Scenario = Scenario::setup()
    .interaction(&[BOLT])
    .battlefield(
        P0,
        &[MASTER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
    )
    .hand(P0, &[BOLT]);

const FLASH_BACK: Action = Action::Cast {
    player: P0,
    card: THINK,
    face: FaceIx::FRONT,
    costs: Castings::only(0),
};

const SCENARIOS: &[Scenario] = &[
    ONE_BOLT
        .titled("Soulfire Grand Master puts the next spell into its owner's hand as it resolves")
        .actions(&[
            ME.activates(MASTER, 1),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.life(23),
            ME.has(Zone::Hand, BOLT, 1),
            ME.has(Zone::Graveyard, BOLT, 0),
        ]),
    // The flashed back spell was not cast from a hand, so the ability still waits for the Bolt.
    Scenario::new("Soulfire Grand Master waits past a spell cast from a graveyard")
        .interaction(&[BOLT, THINK])
        .battlefield(
            P0,
            &[
                MASTER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, MOUNTAIN,
            ],
        )
        .graveyard(P0, &[THINK])
        .hand(P0, &[BOLT])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(MASTER, 1),
            Resolve,
            FLASH_BACK,
            Resolve,
            ME.has(Zone::Exile, THINK, 1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.has(Zone::Hand, BOLT, 1),
        ]),
    // Each activation is about the next cast, so the one spell uses up both and the Shock after it
    // goes to the graveyard.
    Scenario::new("two activations of Soulfire Grand Master return one spell once")
        .interaction(&[BOLT, SHOCK])
        .battlefield(
            P0,
            &[
                MASTER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
                MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[BOLT, SHOCK])
        .actions(&[
            ME.activates(MASTER, 1),
            Resolve,
            ME.activates(MASTER, 1),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.has(Zone::Hand, BOLT, 1),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(15),
            ME.life(25),
            ME.has(Zone::Graveyard, SHOCK, 1),
            ME.has(Zone::Hand, BOLT, 1),
        ]),
    ONE_BOLT
        .titled("a countered spell is not put into a hand by Soulfire Grand Master")
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTER])
        .interaction(&[BOLT])
        .actions(&[
            ME.activates(MASTER, 1),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.casts(COUNTER),
            THEM.life(20),
            ME.life(20),
            ME.has(Zone::Graveyard, BOLT, 1),
            ME.has(Zone::Hand, BOLT, 0),
        ]),
    // The first Bolt kills the only target of the second, which doesn't resolve.
    Scenario::new("a spell with no legal target is not put into a hand by Soulfire Grand Master")
        .interaction(&[BOLT])
        .battlefield(
            P0,
            &[MASTER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS, MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.activates(MASTER, 1),
            Resolve,
            ME.casts(BOLT),
            ME.targets(BEARS),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.life(20),
            ME.has(Zone::Graveyard, BOLT, 1),
            ME.has(Zone::Hand, BOLT, 0),
        ]),
    // It leaves as its own controller's Bolt resolves, and the Bolt still goes to the hand.
    ONE_BOLT
        .titled("a spell returns to hand after Soulfire Grand Master dies")
        .actions(&[
            ME.activates(MASTER, 1),
            Resolve,
            ME.casts(BOLT),
            ME.targets(MASTER),
            Resolve,
            ME.life(23),
            ME.controls(MASTER, 0),
            ME.has(Zone::Hand, BOLT, 1),
        ]),
    // The Bears deal the damage, and they have no lifelink.
    Scenario::new("Soulfire Grand Master counts no damage a creature deals for a spell")
        .interaction(&[BITE])
        .battlefield(P0, &[MASTER, BEARS, FOREST, FOREST])
        .battlefield(P1, &[BEARS])
        .hand(P0, &[BITE])
        .actions(&[
            ME.casts(BITE),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.life(20),
        ]),
    // The copy is a spell its controller controls, so it has lifelink, but no card goes to a hand
    // for it.
    Scenario::new("a copy of a spell has lifelink under Soulfire Grand Master and is not returned")
        .interaction(&[BOLT, REVERBERATE])
        .battlefield(
            P0,
            &[
                MASTER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[BOLT, REVERBERATE])
        .actions(&[
            ME.activates(MASTER, 1),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.casts(REVERBERATE),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            THEM.life(14),
            ME.life(26),
            ME.has(Zone::Hand, BOLT, 1),
            ME.has(Zone::Graveyard, REVERBERATE, 1),
        ]),
    // CR 616.1: the spell's controller chooses which of the two replacements applies.
    ONE_BOLT
        .titled("a spell returns to hand under Rest in Peace if its controller chooses that")
        .interaction(&[BOLT, REST])
        .battlefield(P1, &[REST])
        .actions(&[
            ME.activates(MASTER, 1),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.picks(MASTER),
            ME.has(Zone::Hand, BOLT, 1),
        ]),
];

/// Three players cast a Bolt after the ability resolves. An opponent's gains the Master's
/// controller no life and is not the "next spell you cast".
const POD_CASTERS: &[Scenario] = &[POD
    .titled("Soulfire Grand Master is about its controller's spells alone in a pod")
    .interaction(&[ADELINE, URZA, REKI, BOLT])
    .battlefield(
        P0,
        &[MASTER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN],
    )
    .hand(P0, &[BOLT])
    .battlefield(P1, &[MOUNTAIN])
    .hand(P1, &[BOLT])
    .actions(&[
        ME.activates(MASTER, 1),
        Resolve,
        ME.passes(),
        THEM.casts(BOLT),
        THEM.targets_player(Player(P2)),
        Resolve,
        Player(P2).life(37),
        ME.life(40),
        THEM.has(Zone::Graveyard, BOLT, 1),
        ME.casts(BOLT),
        ME.targets_player(Player(P2)),
        Resolve,
        Player(P2).life(34),
        ME.life(43),
        ME.has(Zone::Hand, BOLT, 1),
    ])];

pub(super) static BY_CARD: &[(&str, &[Scenario])] = &[(MASTER, SCENARIOS), (MASTER, POD_CASTERS)];
