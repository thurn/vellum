//! "Except if this creature was embalmed": a copy exception only an embalmed token takes.

use super::{Ability, EXCEPT_IF_EMBALMED};
use crate::continuous::Rewrite;

impl Ability {
    /// Of an ability by which its permanent may enter as a copy
    /// ([`crate::Replacement::enter_as_copy`]): its exception applies only if the permanent is
    /// an embalmed token, one whose own copiable values carry [`crate::EMBALMED`] ([CR 702.128a],
    /// [CR 707.9b]). Vizier of Many Faces' "except if this creature was embalmed, the token has
    /// no mana cost, it's white, and it's a Zombie in addition to its other types."
    ///
    /// # Panics
    ///
    /// If this has no such exception.
    ///
    /// [CR 702.128a]: https://yawgatog.com/resources/magic-rules/#R702128a
    /// [CR 707.9b]: https://yawgatog.com/resources/magic-rules/#R7079b
    #[must_use]
    pub const fn only_if_embalmed(self) -> Ability {
        assert!(
            matches!(
                self.replacement(),
                Some(replacement)
                    if matches!(replacement.rewrite, Rewrite::EnterAsCopy { except: Some(_), .. })
            ),
            "only an exception of entering as a copy waits for embalm"
        );
        self.flagged(EXCEPT_IF_EMBALMED, true)
    }

    /// Whether this is [`Ability::only_if_embalmed`].
    pub const fn is_only_if_embalmed(&self) -> bool {
        self.flags & EXCEPT_IF_EMBALMED != 0
    }
}
