//! A permanent replacing where the cards its controller discards go.

use super::{Replaced, Replacement, Rewrite};

impl Replacement {
    /// "If a spell or ability an opponent controls causes you to discard a card, you may reveal
    /// that card and put it on top of your library instead of putting it anywhere else"
    /// ([CR 614.1a]): "Effects that use the word “instead” are replacement effects." The
    /// card is still discarded, so abilities that trigger on a discard see it. "Anywhere else"
    /// also replaces the exile of madness. A cost the player pays for a spell or ability of
    /// their own, and the discard of the cleanup step, are caused by no opponent. Nephalia
    /// Academy.
    ///
    /// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
    pub const DISCARDED_TO_LIBRARY_TOP: Replacement = Replacement {
        replaces: Replaced::ControllerDiscardsByOpponent,
        rewrite: Rewrite::MayRevealToLibraryTop,
    };
}
