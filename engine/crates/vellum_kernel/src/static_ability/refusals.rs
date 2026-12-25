//! What the abilities of a card may not say in an effect, apart from what the layers can
//! apply of one static ability ([`super::applied`]).
//!
//! Implements: none. Checks card definitions for the card table.

use vellum_card::{Effect, Modification};

/// Whether an instruction, or one inside it, sets a power to an amount.
pub(super) fn sets_power(effect: &Effect) -> bool {
    effect.any(&|effect| {
        effect
            .modifications()
            .iter()
            .any(|m| matches!(m, Modification::DefinePt { .. }))
    })
}
