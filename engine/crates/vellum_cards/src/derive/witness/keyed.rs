//! Witnesses for the ways to cast a card that a keyword of the `CostKeyword` table names: the
//! positions under which a keyed way is offered, so that its cost and condition are seen. Also
//! squad's, a cost paid any number of times, with the mana for two payments.

use vellum_engine::card::{CardDef, CastingOption, CostKeyword, ReducingKeyword};
use vellum_scenario::Permanent;

use super::{DAMAGED_OPPONENT, Witness};
use crate::{names, props};

/// Web-slinging and sneak with a tapped creature of player 0's to return to hand
/// (CR 702.188a): with none, the way is not offered.
const TAPPED_CREATURE: Witness = Witness {
    words: "with a tapped creature",
    mine: &[Permanent::new(props::VANILLA.card).tapped()],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Jump-start with a card in player 0's hand to discard (CR 702.133a): with none, the card is
/// not cast from the graveyard.
const CARD_TO_DISCARD: Witness = Witness {
    words: "with a card to discard",
    mine: &[],
    theirs: &[],
    hand: &[names::ISLAND],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Squad with two of each basic land of player 0's on top of what the opening pays the spell
/// with, so that the count step offers zero, one and two payments of any squad cost of two
/// mana symbols (CR 702.157a). With no mana to spare, the count is never asked.
const SQUAD_MANA: Witness = Witness {
    words: "with mana for two squad payments",
    mine: &[
        Permanent::new(names::PLAINS),
        Permanent::new(names::PLAINS),
        Permanent::new(names::ISLAND),
        Permanent::new(names::ISLAND),
        Permanent::new(names::SWAMP),
        Permanent::new(names::SWAMP),
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::MOUNTAIN),
        Permanent::new(names::FOREST),
        Permanent::new(names::FOREST),
    ],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// Harmonize with an untapped 3-power creature of player 0's to tap (CR 702.180a): its power
/// reduces the cost, which with none may not be payable.
const CREATURE_TO_TAP: Witness = Witness {
    words: "with a 3-power creature to tap",
    mine: &[Permanent::new(props::FLIER.card)],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[],
    mine_library: &[],
    prelude: &[],
};

/// The witnesses of `def`'s keyed ways: after Lightning Bolt to the opponent for spectacle
/// (an opponent lost life) and surge (a spell was cast this turn), a tapped creature for
/// web-slinging, a card to discard for jump-start, a creature to tap for harmonize, and
/// squad's mana.
pub(super) fn keyed_witnesses(def: &CardDef) -> Vec<&'static Witness> {
    let mut found: Vec<&'static Witness> = Vec::new();
    if def
        .faces
        .iter()
        .flat_map(|face| face.casting)
        .any(|option| matches!(option, CastingOption::Squad(_)))
    {
        found.push(&SQUAD_MANA);
    }
    let harmonizes = def
        .faces
        .iter()
        .flat_map(|face| face.casting)
        .any(|option| {
            matches!(
                option,
                CastingOption::Reduced {
                    keyword: ReducingKeyword::Harmonize,
                    ..
                }
            )
        });
    if harmonizes {
        found.push(&CREATURE_TO_TAP);
    }
    let keywords =
        def.faces
            .iter()
            .flat_map(|face| face.casting)
            .filter_map(|option| match *option {
                CastingOption::Keyed { keyword, .. } => Some(keyword),
                _ => None,
            });
    for keyword in keywords {
        let witness = match keyword {
            CostKeyword::Spectacle | CostKeyword::Surge => &DAMAGED_OPPONENT,
            CostKeyword::WebSlinging => &TAPPED_CREATURE,
            CostKeyword::JumpStart => &CARD_TO_DISCARD,
            // Sneak's declare blockers window is not offered yet.
            CostKeyword::Sneak => continue,
        };
        if !found.iter().any(|&w| std::ptr::eq(w, witness)) {
            found.push(witness);
        }
    }
    found
}
