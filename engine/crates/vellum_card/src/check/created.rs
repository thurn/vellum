//! The tokens an instruction creates.

use super::{Checked, Malformed};
use crate::Effect;

/// Whether `effect` creates tokens attached to a permanent that can't be yet: only token copies
/// are, and those are not attacking.
pub(super) const fn attached_conflicts(effect: &Effect) -> bool {
    if let Effect::CreateTokens { arrival, .. } = effect {
        return arrival.attached_to.is_some();
    }
    if let Effect::CreateCopies { arrival, .. } = effect {
        return arrival.attached_to.is_some() && arrival.attacking.is_some();
    }
    false
}

/// Whether `token` can be created X/X, as endure does: one face [`crate::Ability::sized_by_x`].
pub(super) const fn sized_token(token: &crate::CardDef) -> Checked {
    let [face] = token.faces else {
        return Err(Malformed::SizedToken);
    };
    let mut i = 0;
    while i < face.abilities.len() {
        if face.abilities[i].is_sized_by_x() {
            return Ok(());
        }
        i += 1;
    }
    Err(Malformed::SizedToken)
}
