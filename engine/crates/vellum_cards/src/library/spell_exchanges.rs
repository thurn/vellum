//! Exchanging control of a permanent and a spell on the stack ([CR 701.12a]): Perplexing
//! Chimera trades itself for a spell an opponent casts, and its controller may then choose new
//! targets for the spell ([CR 115.7d]).
//!
//! [CR 115.7d]: https://yawgatog.com/resources/magic-rules/#R1157d
//! [CR 701.12a]: https://yawgatog.com/resources/magic-rules/#R70112a

use vellum_scenario::prelude::{ME, P0, P1, Resolve, Scenario, THEM, TurnStep, Zone};
use vellum_scenario::{GameFormat, P2};
use vellum_scenario_types::{Player, stack};

use crate::{names, props};

const CHIMERA: &str = names::PERPLEXING_CHIMERA;
const BOLT: &str = names::LIGHTNING_BOLT;
const PACIFISM: &str = names::PACIFISM;
const ADELINE: &str = names::ADELINE_RESPLENDENT_CATHAR;
const URZA: &str = names::URZA_LORD_HIGH_ARTIFICER;
const REKI: &str = names::REKI_THE_HISTORY_OF_KAMIGAWA;
const SAMBAR: &str = props::VANILLA.card;
const BEARS: &str = props::GREEN_CREATURE.card;
const COUNTER: &str = props::INSTANT.card;

/// The opponent's turn, with Perplexing Chimera and a creature on P0's side.
const FACING_CHIMERA: Scenario = Scenario::new("facing Perplexing Chimera")
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[CHIMERA, SAMBAR]);

/// The opponent has a creature and casts Lightning Bolt.
const BOLTED: Scenario = FACING_CHIMERA
    .interaction(&[BOLT])
    .battlefield(P1, &[names::MOUNTAIN, BEARS])
    .hand(P1, &[BOLT]);

pub const SCENARIOS: &[Scenario] = &[
    // A permanent spell enters under the control of the spell's controller (CR 608.3a), and a
    // spell with no target asks for no new one.
    FACING_CHIMERA
        .titled("a creature spell exchanged for Perplexing Chimera enters under its new controller")
        .battlefield(P1, &[names::FOREST, names::FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            Resolve,
            ME.yes(),
            THEM.controls(CHIMERA, 1),
            ME.controls(CHIMERA, 0),
            stack(1),
            Resolve,
            ME.controls(BEARS, 1),
            THEM.controls(BEARS, 0),
        ]),
    // The card still goes to its owner's graveyard (CR 608.2n).
    BOLTED
        .titled("a spell exchanged for Perplexing Chimera is given a new target")
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(SAMBAR),
            Resolve,
            ME.yes(),
            ME.targets(BEARS),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            ME.controls(SAMBAR, 1),
            THEM.controls(CHIMERA, 1),
            THEM.has(Zone::Graveyard, BOLT, 1),
            ME.has(Zone::Graveyard, BOLT, 0),
        ]),
    BOLTED
        .titled("a spell exchanged for Perplexing Chimera may keep its target")
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(SAMBAR),
            Resolve,
            ME.yes(),
            ME.targets(SAMBAR),
            Resolve,
            ME.has(Zone::Graveyard, SAMBAR, 1),
            THEM.controls(CHIMERA, 1),
        ]),
    BOLTED
        .titled("declining the exchange with Perplexing Chimera chooses no new target")
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(SAMBAR),
            Resolve,
            ME.no(),
            Resolve,
            ME.has(Zone::Graveyard, SAMBAR, 1),
            ME.controls(CHIMERA, 1),
        ]),
    // An Aura spell is given a new target as any other spell is, and the Aura enters attached to
    // it under its new controller's control.
    FACING_CHIMERA
        .titled("an Aura spell exchanged for Perplexing Chimera enchants the new target")
        .interaction(&[PACIFISM])
        .battlefield(P1, &[names::PLAINS, names::PLAINS, BEARS])
        .hand(P1, &[PACIFISM])
        .actions(&[
            THEM.casts(PACIFISM),
            THEM.targets(SAMBAR),
            Resolve,
            ME.yes(),
            ME.targets(BEARS),
            Resolve,
            ME.controls(PACIFISM, 1),
            THEM.controls(PACIFISM, 0),
        ]),
    // CR 701.12a: "if the entire exchange can't be completed, no part of the exchange occurs."
    // The second Lightning Bolt destroys the Chimera under the first one's trigger.
    FACING_CHIMERA
        .titled("Perplexing Chimera that has left the battlefield is exchanged for nothing")
        .interaction(&[BOLT])
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[BOLT, BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            THEM.casts(BOLT),
            THEM.targets(CHIMERA),
            Resolve,
            ME.no(),
            Resolve,
            ME.has(Zone::Graveyard, CHIMERA, 1),
            Resolve,
            stack(1),
            Resolve,
            ME.life(17),
        ]),
    FACING_CHIMERA
        .titled("a spell countered before the exchange leaves Perplexing Chimera where it is")
        .battlefield(P0, &[CHIMERA, names::ISLAND, names::ISLAND])
        .hand(P0, &[COUNTER])
        .battlefield(P1, &[names::FOREST, names::FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            ME.casts(COUNTER),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            stack(0),
            ME.controls(CHIMERA, 1),
        ]),
    // CR 701.12b: the player who took the spell for the first Chimera controls the second too, so
    // the second exchange does nothing.
    FACING_CHIMERA
        .titled("a second Perplexing Chimera isn't exchanged for the spell the first one took")
        .battlefield(P0, &[CHIMERA, CHIMERA])
        .battlefield(P1, &[names::FOREST, names::FOREST])
        .hand(P1, &[BEARS])
        .actions(&[
            THEM.casts(BEARS),
            Resolve,
            ME.yes(),
            Resolve,
            stack(1),
            ME.controls(CHIMERA, 1),
            THEM.controls(CHIMERA, 1),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    // The third player takes the Chimera for Lightning Bolt while its first trigger waits. That
    // trigger's controller then exchanges it for the creature spell though they control neither,
    // and it goes to the player who cast that spell and to no other opponent.
    Scenario::new("Perplexing Chimera is exchanged for a spell by a player who controls neither")
        .interaction(&[BOLT, ADELINE, URZA, REKI])
        .seats(3)
        .format(GameFormat::Commander)
        .at(2, P1, TurnStep::PrecombatMain)
        .command_zone(P0, &[ADELINE])
        .command_zone(P1, &[URZA])
        .command_zone(P2, &[REKI])
        .battlefield(P0, &[CHIMERA])
        .battlefield(P1, &[names::FOREST, names::FOREST])
        .hand(P1, &[BEARS])
        .battlefield(P2, &[names::MOUNTAIN])
        .hand(P2, &[BOLT])
        .actions(&[
            Player(P1).casts(BEARS),
            Player(P2).casts(BOLT),
            Player(P2).targets_player(Player(P0)),
            Resolve,
            Player(P0).yes(),
            Player(P0).targets_player(Player(P2)),
            Player(P2).controls(CHIMERA, 1),
            Resolve,
            Player(P2).life(37),
            Resolve,
            Player(P0).yes(),
            Player(P1).controls(CHIMERA, 1),
            Resolve,
            Player(P2).controls(BEARS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(CHIMERA, SCENARIOS)];
