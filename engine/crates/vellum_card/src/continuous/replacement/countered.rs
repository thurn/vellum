//! Replacements of a spell being countered.

use super::{Replaced, Replacement, Rewrite};

impl Replacement {
    /// "If a spell or ability you control would counter a spell, instead exile that spell and you
    /// may play that card without paying its mana cost" ([`Rewrite::ExileAndMayPlayFree`]). The
    /// spell was never countered, so nothing that asks whether it was finds that it was. (Guile)
    pub const COUNTERED_TO_EXILE: Replacement = Replacement {
        replaces: Replaced::CounteredByYou,
        rewrite: Rewrite::ExileAndMayPlayFree,
    };
}
