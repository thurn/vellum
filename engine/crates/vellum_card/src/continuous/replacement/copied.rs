//! Replacements of a spell being copied.

use super::{Replaced, Replacement, Rewrite};
use crate::effect::Players;

impl Replacement {
    /// "If [players] would copy a spell one or more times, instead copy it that many times plus an
    /// additional time. You may choose new targets for the additional copy."
    /// ([`Rewrite::ExtraSpellCopy`]). It adds one copy to each spell copied, however many times the
    /// effect copies it, and nothing where it copies the spell no times. Copying an ability or a
    /// card is not copying a spell. Each such ability applies once ([CR 614.5]): "A replacement
    /// effect doesn’t invoke itself repeatedly; it gets only one opportunity to affect an event or
    /// any modified events that may replace that event." So two of them add two copies. Twinning
    /// Staff.
    ///
    /// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
    pub const fn copies_spell_again(players: Players) -> Replacement {
        Replacement {
            replaces: Replaced::CopySpell(players),
            rewrite: Rewrite::ExtraSpellCopy,
        }
    }
}
