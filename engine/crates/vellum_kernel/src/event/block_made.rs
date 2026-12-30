//! [`BlockMade`]: how a creature came to block an attacker.
//!
//! Implements: none. The rules' combat module blocks, and the trigger matcher reads this.

use crate::layout::Layout;
use crate::relayout::slot;

/// How the creature of an [`super::Event::Block`] or [`super::Event::Blocked`] came to block, which
/// says what triggers on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockMade<L: Layout> {
    /// It was declared as a blocker. The whole declaration is made before the first pair is matched.
    Declared,
    /// An effect removed it from combat and had it block again, so it "blocks" once more though it
    /// was not declared (see CR 509.3a). The attacker was a blocked creature all along. `beside` is
    /// the slot of the other creature that the effect did this to at the same time.
    Again { beside: L::Slot },
    /// It was put onto the battlefield blocking, or moved to another attacker, or it is no creature
    /// at all and an effect says that the attacker becomes blocked. It never "blocked", though the
    /// attacker becomes blocked by it (see CR 509.3d, see CR 509.4).
    Undeclared,
}

impl<L: Layout> BlockMade<L> {
    /// Whether abilities that trigger when a creature blocks do.
    #[inline]
    pub const fn blocks(self) -> bool {
        matches!(self, BlockMade::Declared | BlockMade::Again { .. })
    }

    /// The same in layout `M`.
    pub(crate) fn relayout<M: Layout>(self) -> BlockMade<M> {
        match self {
            BlockMade::Declared => BlockMade::Declared,
            BlockMade::Again { beside } => BlockMade::Again {
                beside: slot(beside),
            },
            BlockMade::Undeclared => BlockMade::Undeclared,
        }
    }
}
