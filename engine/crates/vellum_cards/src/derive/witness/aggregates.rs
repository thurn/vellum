//! Witnesses for amounts read over a set of objects: "the greatest [stat] among" and "the
//! number of basic land types among".

use vellum_card::{Amount, Node, Quality, Stat};
use vellum_engine::card::CardDef;
use vellum_scenario::Permanent;

use super::Witness;
use crate::names;

/// Savannah Lions, a 2/1 with mana value 1, under player 0's control: its power is greater
/// than its toughness and its mana value, so a mutant that reads the greatest toughness or
/// mana value in place of the greatest power, or the reverse, differs.
const POWER_OVER_TOUGHNESS: Witness = Witness {
    words: "with a 2/1 of mana value 1",
    mine: &[Permanent::new(names::SAVANNAH_LIONS)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Gray Ogre, a 2/2 with mana value 3, under player 0's control: a mutant that reads the
/// greatest toughness in place of the greatest mana value, or the reverse, differs.
const MANA_VALUE_OVER_TOUGHNESS: Witness = Witness {
    words: "with a 2/2 of mana value 3",
    mine: &[Permanent::new(names::GRAY_OGRE)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Dryad Arbor and a Forest under player 0's control: one basic land type between them
/// (CR 305.6), and two card types, land and creature. A mutant that counts card types in place
/// of basic land types differs.
const ARBOR_AND_FOREST: Witness = Witness {
    words: "with Dryad Arbor and a Forest",
    mine: &[
        Permanent::new(names::DRYAD_ARBOR),
        Permanent::new(names::FOREST),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The witnesses of the greatest and distinct amounts `def` reads, each once.
pub(super) fn aggregate_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let (mut greatest, mut domain) = (false, false);
    def.walk(&mut |node| match node {
        Node::Amount(Amount::Greatest(Stat::Power | Stat::Toughness | Stat::ManaValue, _)) => {
            greatest = true;
        }
        Node::Amount(Amount::Distinct(Quality::BasicLandType, _)) => domain = true,
        _ => {}
    });
    let mut found = Vec::new();
    if greatest {
        found.extend([&POWER_OVER_TOUGHNESS, &MANA_VALUE_OVER_TOUGHNESS]);
    }
    if domain {
        found.push(&ARBOR_AND_FOREST);
    }
    found
}
