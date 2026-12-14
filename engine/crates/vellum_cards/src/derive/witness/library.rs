//! Witnesses for a look at the top of a library that chooses among the cards by a filter, as
//! Collected Company's "Put up to two creature cards with mana value 3 or less from among them
//! onto the battlefield": the top six cards hold none, one or three small creatures, so the
//! filter, the count and where the chosen cards go each change what the player can take.

use vellum_card::Taken;
use vellum_engine::card::Effect;

use super::Witness;
use crate::names;

/// The top six cards of player 0's library, with `creatures` among lands.
const fn top(words: &'static str, library: &'static [&'static str]) -> Witness {
    Witness {
        words,
        mine: &[],
        theirs: &[],
        hand: &[],
        theirs_graveyard: &[],
        mine_graveyard: &[],
        mine_library: library,
        life: None,
        prelude: &[],
    }
}

/// None, one and three creatures of mana value 1 and 2 among the top six cards.
const ELIGIBLE: [Witness; 3] = [
    top(
        "with no creature among the top six cards",
        &[names::FOREST; 6],
    ),
    top(
        "with one creature among the top six cards",
        &[
            names::FOREST,
            names::SAVANNAH_LIONS,
            names::FOREST,
            names::FOREST,
            names::FOREST,
            names::FOREST,
        ],
    ),
    top(
        "with three creatures among the top six cards",
        &[
            names::SAVANNAH_LIONS,
            names::FOREST,
            names::GRIZZLY_BEARS,
            names::FOREST,
            names::EAGER_CADET,
            names::FOREST,
        ],
    ),
];

/// The witnesses of a look that chooses by a filter or puts the cards anywhere but the hand.
/// The plain "put two of them into your hand" and "you may reveal a [filter] card from among
/// them and put it into your hand" have none, so their generated scenarios stay as they were.
pub(super) fn library_witnesses(effect: &Effect) -> &'static [Witness] {
    match effect {
        Effect::Dig {
            take: Taken::Choose(choose),
            ..
        } if !choose.is_into_hand() && !choose.is_may_reveal_into_hand() => &ELIGIBLE,
        _ => &[],
    }
}
