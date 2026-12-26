//! The witness for a permanent with the keywords of the creature cards its spell's delve exiled
//! ([`vellum_card::LentFrom::DelvePayment`]): the starting graveyard has an instant alone, so
//! without another card the ability never has anything to give.

use vellum_engine::card::CardDef;

use super::Witness;
use crate::names;

/// Two cards to delve, a creature card with three keywords above the instant. The caster may
/// exile either, both or none.
const KEYWORDS_TO_DELVE: Witness = Witness {
    words: "with a creature card with flying, deathtouch and lifelink to delve",
    mine: &[],
    theirs: &[],
    hand: &[],
    theirs_graveyard: &[],
    mine_graveyard: &[names::VAMPIRE_NIGHTHAWK],
    mine_library: &[],
    prelude: &[],
};

/// The witness, if a face of `def` reads the keywords of the cards its delve exiled.
pub(super) fn delved_witnesses(def: &CardDef) -> &'static [Witness] {
    if (def.faces.iter()).any(vellum_card::Face::reads_delved_keywords) {
        &[KEYWORDS_TO_DELVE]
    } else {
        &[]
    }
}
