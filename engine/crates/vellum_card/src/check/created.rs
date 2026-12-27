//! The tokens an instruction creates.

use super::{Checked, Malformed, Scope};
use crate::Effect;

/// Checks [`Effect::CreateTokens`]. When `player` is a group (`each_player()`), the count may
/// be [`crate::Amount::ThoseOf`]`(`[`crate::Players::ThatPlayer`]`)` with no attacking arrival
/// (as Descent of the Dragons counts creatures destroyed under each controller).
pub(super) const fn check_tokens(
    scope: Scope<'_>,
    player: &crate::Players,
    count: &crate::Amount,
    effect: &Effect,
) -> Checked {
    let per_recipient = player.is_each()
        && matches!(count, crate::Amount::ThoseOf(crate::Players::ThatPlayer))
        && matches!(
            effect,
            Effect::CreateTokens {
                arrival: crate::Arrival {
                    attacking: None,
                    ..
                },
                ..
            }
        );
    let each = Scope {
        for_a_player: scope.for_a_player || per_recipient,
        ..scope
    };
    let others = match effect.operands().others {
        Some(other) => scope.players(other),
        None => Ok(()),
    };
    let players = scope.players(player);
    let amount = each.amount(count);
    if players.is_err() {
        players
    } else if others.is_err() {
        others
    } else {
        amount
    }
}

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
