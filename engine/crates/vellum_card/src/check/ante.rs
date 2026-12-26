//! Which cards may say an instruction about the ante zone ([`crate::KeywordEffect::Ante`]).

use super::{Checked, Malformed, Scope};

impl Scope<'_> {
    /// Whether the face says that only a game for ante may have its card (see CR 407.3): in any
    /// other game the instruction would do nothing, and no table would refuse the card.
    pub(super) const fn only_for_ante(self) -> Checked {
        let abilities = self.face.abilities;
        let mut i = 0;
        while i < abilities.len() {
            if abilities[i].is_only_for_ante() {
                return Ok(());
            }
            i += 1;
        }
        Err(Malformed::Ante)
    }
}
