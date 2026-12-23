//! Witnesses for void ([`Condition::VOID`](vellum_card::Condition::VOID)): "if a nonland
//! permanent left the battlefield this turn or a spell was warped this turn", of every player.
//! Each is one thing that happened earlier in the turn. Four of them turn void on, one for each
//! half of the condition and each player, and the last leaves it off though a land left and a
//! spell was cast.

use vellum_card::{Amount, CardDef, Castings, FaceIx, Node, Seat, Tally};
use vellum_scenario::{Action, P0, P1, Permanent};
use vellum_scenario_types::{ME, Resolve};

use super::Witness;
use crate::{names, props};

/// `player` casts Red Tiger Mechan, a creature with haste and no other ability, for its warp
/// cost of {1}{R}.
const fn warps(player: Seat) -> Action {
    Action::Cast {
        player,
        card: names::RED_TIGER_MECHAN,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    }
}

const fn earlier(
    words: &'static str,
    mine: &'static [Permanent],
    theirs: &'static [Permanent],
    hand: &'static [&'static str],
    prelude: &'static [Action],
) -> Witness {
    Witness {
        words,
        mine,
        theirs,
        hand,
        theirs_graveyard: &[],
        mine_graveyard: &[],
        mine_library: &[],
        prelude,
    }
}

static VOID: [Witness; 5] = [
    earlier(
        "after an opponent's creature left",
        &[Permanent::new(names::PLAINS)],
        &[Permanent::new(names::GRIZZLY_BEARS)],
        &[names::SWORDS_TO_PLOWSHARES],
        &[
            ME.casts(names::SWORDS_TO_PLOWSHARES),
            ME.targets(names::GRIZZLY_BEARS),
            Resolve,
        ],
    ),
    earlier(
        "after your own creature left",
        &[
            Permanent::new(names::PLAINS),
            Permanent::new(names::GRIZZLY_BEARS),
        ],
        &[],
        &[names::SWORDS_TO_PLOWSHARES],
        &[
            ME.casts(names::SWORDS_TO_PLOWSHARES),
            ME.targets(names::GRIZZLY_BEARS),
            Resolve,
        ],
    ),
    earlier(
        "after you warped a spell",
        &[Permanent::new(names::MOUNTAIN); 2],
        &[],
        &[names::RED_TIGER_MECHAN],
        &[warps(P0), Resolve],
    ),
    // Vedalken Orrery lets player 1 cast it in player 0's turn.
    earlier(
        "after an opponent warped a spell",
        &[],
        &[
            Permanent::new(names::VEDALKEN_ORRERY),
            Permanent::new(names::MOUNTAIN),
            Permanent::new(names::MOUNTAIN),
        ],
        &[],
        &[ME.passes(), warps(P1), Resolve],
    ),
    earlier(
        "after a land left",
        &[Permanent::new(names::MOUNTAIN); 3],
        &[],
        &[names::STONE_RAIN],
        &[
            ME.casts(names::STONE_RAIN),
            ME.targets(props::NONBASIC_LAND.card),
            Resolve,
        ],
    ),
];

/// The void witnesses, if `def` reads either half of the condition anywhere.
pub(super) fn void_witnesses(def: &CardDef) -> &'static [Witness] {
    let mut asks = false;
    def.walk(&mut |node| {
        asks |= matches!(
            node,
            Node::Amount(Amount::Tally(
                _,
                Tally::NonlandsLeft | Tally::SpellsWarped,
                _
            ))
        );
    });
    if asks { &VOID } else { &[] }
}
