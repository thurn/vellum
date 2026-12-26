//! Whether a game is played for ante, which its table says.
//!
//! Implements: CR 407.1

use crate::fit::Misfit;
use crate::format::ZoneRule;
use crate::layout::Layout;
use crate::state::State;

use super::GameTable;

impl GameTable {
    /// Makes this a table for ante ([CR 407.1]): "Playing Magic games for ante is now
    /// considered an optional variation on the game". It is no [`crate::format::Format`],
    /// since games of several formats can be played for ante.
    ///
    /// [CR 407.1]: https://yawgatog.com/resources/magic-rules/#R4071
    pub fn play_for_ante(&mut self) {
        self.ante = true;
    }

    /// Whether the game is played for ante ([`GameTable::play_for_ante`]).
    #[inline]
    pub fn for_ante(&self) -> bool {
        self.ante
    }

    /// Whether layout `M` can deal the table as far as ante goes. No layout deals the
    /// shared-deck format for ante: a card in its library has no owner to ante it.
    pub(crate) fn ante_fits<M: Layout>(&self) -> Result<(), Misfit> {
        if !self.ante {
            Ok(())
        } else if self.format.zones() == ZoneRule::SharedLibraryAndGraveyard {
            Err(Misfit::AnteShared)
        } else if !State::<M>::KEEPS_ANTE {
            Err(Misfit::Ante)
        } else {
            Ok(())
        }
    }
}
