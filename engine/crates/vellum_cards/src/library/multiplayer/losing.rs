//! What happens when a chosen player of a three-seat game loses it ([CR 104.3]), and the choice of
//! that player among several opponents.
//!
//! [CR 104.3]: https://yawgatog.com/resources/magic-rules/#R1043

use vellum_scenario::{Action, P0, P1, P2, Scenario};
use vellum_scenario_types::{Player, Resolve, wins};

use super::{ADELINE, BOLT, POD, REKI, URZA};
use crate::names;

const ZENOS: &str = names::ZENOS_YAE_GALVUS;
const SHINRYU: &str = names::SHINRYU_TRANSCENDENT_RIVAL;
const COURSER: &str = names::CENTAUR_COURSER;

/// P0 casts Zenos, whose only creature to choose is P1's Centaur Courser, and has
/// Murder for it and Lightning Bolt for a player.
const RIVAL: Scenario = POD
    .interaction(&[ADELINE, URZA, REKI, BOLT, names::MURDER])
    .hand(P0, &[ZENOS, names::MURDER, BOLT])
    .battlefield(
        P0,
        &[
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::SWAMP,
            names::MOUNTAIN,
        ],
    )
    .battlefield(P1, &[COURSER])
    .library(P0, &[names::PLAINS; 8])
    .library(P1, &[names::ISLAND; 8])
    .library(P2, &[names::FOREST; 8])
    .life(P1, 3)
    .life(P2, 3);

/// Zenos transforms into Shinryu as the Courser dies, and P0 chooses P2 as it does.
const CHOOSES_P2: [Action; 8] = [
    Player(P0).casts(ZENOS),
    Resolve,
    Resolve,
    Player(P0).casts(names::MURDER),
    Player(P0).targets(COURSER),
    Resolve,
    Resolve,
    Player(P0).chooses_player(Player(P2)),
];

/// "When the chosen player loses the game, you win the game" triggers as that player leaves
/// ([CR 104.3b]): "If a player's life total is 0 or less, that player loses the game the next time a
/// player would receive priority." The rest of the table loses only as the trigger resolves.
/// Another player losing does nothing.
///
/// [CR 104.3b]: https://yawgatog.com/resources/magic-rules/#R1043b
pub const CHOSEN_PLAYER_LOSES: &[Scenario] = &[
    RIVAL
        .titled("the chosen player losing the game wins it for the player who chose them")
        .actions(&[
            CHOOSES_P2[0],
            CHOOSES_P2[1],
            CHOOSES_P2[2],
            CHOOSES_P2[3],
            CHOOSES_P2[4],
            CHOOSES_P2[5],
            CHOOSES_P2[6],
            CHOOSES_P2[7],
            Player(P0).controls(SHINRYU, 1),
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P2)),
            Resolve,
            Player(P1).life(3),
            Resolve,
            wins(Player(P0)),
        ]),
    RIVAL
        .titled("a player who was not chosen losing the game wins it for nobody")
        .actions(&[
            CHOOSES_P2[0],
            CHOOSES_P2[1],
            CHOOSES_P2[2],
            CHOOSES_P2[3],
            CHOOSES_P2[4],
            CHOOSES_P2[5],
            CHOOSES_P2[6],
            CHOOSES_P2[7],
            Player(P0).casts(BOLT),
            Player(P0).targets_player(Player(P1)),
            Resolve,
            vellum_scenario_types::stack(0),
            Player(P2).life(3),
            Player(P0).controls(SHINRYU, 1),
        ]),
];
