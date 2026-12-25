//! Witnesses for what changed zones earlier in the turn ([`Tally::ZoneMoves`] and
//! [`Filter::PutIntoGraveyardThisTurn`]): "for each nontoken creature put into your graveyard from
//! the battlefield this turn", "if a permanent was put into your hand from the battlefield this
//! turn", "creature card in your graveyard that was put there from the battlefield this turn". Each
//! is one move, by a creature of either player or a token, from the battlefield or the library, to
//! a graveyard or a hand.

use vellum_card::{Amount, CardDef, Filter, Node, Tally};
use vellum_scenario::{Action, Permanent};
use vellum_scenario_types::{ME, Resolve};

use super::Witness;
use crate::names;

const BEARS: &str = names::GRIZZLY_BEARS;
const BOLT: &str = names::LIGHTNING_BOLT;
const GOBLIN: &str = "Goblin Token";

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

static MOVES: [Witness; 5] = [
    earlier(
        "after your own creature died",
        &[Permanent::new(names::MOUNTAIN), Permanent::new(BEARS)],
        &[],
        &[BOLT],
        &[ME.casts(BOLT), ME.targets(BEARS), Resolve],
    ),
    earlier(
        "after an opponent's creature died",
        &[Permanent::new(names::MOUNTAIN)],
        &[Permanent::new(BEARS)],
        &[BOLT],
        &[ME.casts(BOLT), ME.targets(BEARS), Resolve],
    ),
    earlier(
        "after your own token died",
        &[
            Permanent::new(names::MOUNTAIN),
            Permanent::new(names::MOUNTAIN),
            Permanent::new(names::MOUNTAIN),
        ],
        &[],
        &[names::DRAGON_FODDER, BOLT],
        &[
            ME.casts(names::DRAGON_FODDER),
            Resolve,
            ME.casts(BOLT),
            ME.targets(GOBLIN),
            Resolve,
        ],
    ),
    earlier(
        "after your own creature returned to your hand",
        &[Permanent::new(names::ISLAND), Permanent::new(BEARS)],
        &[],
        &[names::UNSUMMON],
        &[ME.casts(names::UNSUMMON), ME.targets(BEARS), Resolve],
    ),
    Witness {
        mine_library: &[BEARS, names::SHIVAN_DRAGON, names::ISLAND, names::ISLAND],
        ..earlier(
            "after you milled two creature cards",
            &[Permanent::new(names::ISLAND)],
            &[],
            &[names::MENTAL_NOTE],
            &[ME.casts(names::MENTAL_NOTE), Resolve],
        )
    },
];

/// The witnesses, if `def` counts such moves or finds the cards that made one.
pub(super) fn zone_move_witnesses(def: &CardDef) -> &'static [Witness] {
    let mut asks = false;
    def.walk(&mut |node| {
        asks |= matches!(
            node,
            Node::Amount(Amount::Tally(_, Tally::ZoneMoves(_), _))
                | Node::Filter(Filter::PutIntoGraveyardThisTurn { .. })
        );
    });
    if asks { &MOVES } else { &[] }
}
