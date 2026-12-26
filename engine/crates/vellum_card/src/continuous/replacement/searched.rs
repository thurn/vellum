//! Replacements of a player searching a library.

use super::{Replaced, Replacement, Rewrite};
use crate::effect::Players;

impl Replacement {
    /// "If [players] would search a library, that player searches the top N cards of that library
    /// instead" ([`Rewrite::SearchTop`]), whoever owns the library, "you" being the permanent's
    /// controller. The player sees only those cards and finds none of the others. It is still a
    /// search of that library, so abilities trigger on it, and the player shuffles all of the
    /// library ([CR 701.23f]): "If searching a zone is replaced with searching a portion of that
    /// zone, any other instructions that refer to searching the zone still apply." Aven
    /// Mindcensor.
    ///
    /// [CR 701.23f]: https://yawgatog.com/resources/magic-rules/#R70123f
    pub const fn searches_top(players: Players, n: u8) -> Replacement {
        Replacement {
            replaces: Replaced::SearchLibrary(players),
            rewrite: Rewrite::SearchTop(n),
        }
    }
}
