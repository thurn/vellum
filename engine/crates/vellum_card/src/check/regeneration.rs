//! What follows a regeneration shield's use ([`crate::Effect::RegenerateThen`]).

use super::{Checked, Malformed, is_reflexive};
use crate::{Ability, AbilityIx, Behavior, Effect, Objects, Replaced, Replacement, Rewrite};

/// Checks that the ability at `then` of `abilities` is one that a regeneration shield can name: "When
/// it regenerates this way", written with [`crate::Trigger::REFLEXIVE`], or "if it regenerates this
/// way", written with [`Replacement::IF_REGENERATED`]. The second is carried out as the destruction is
/// replaced, where no question can wait, so its effect asks nothing.
pub(super) const fn rider(abilities: &[Ability], then: AbilityIx) -> Checked {
    if is_reflexive(abilities, then) {
        return Ok(());
    }
    if then.index() < abilities.len()
        && follows_a_shield(&abilities[then.index()])
        && matches!(abilities[then.index()].body(), Behavior::Data(effect) if !effect.asks())
    {
        return Ok(());
    }
    Err(Malformed::Delayed)
}

/// Whether `ability` is written with [`Replacement::IF_REGENERATED`].
const fn follows_a_shield(ability: &Ability) -> bool {
    matches!(
        ability.replacement(),
        Some(Replacement {
            replaces: Replaced::None,
            rewrite: Rewrite::Also,
        })
    )
}

/// Whether `ability` is "you gain control of that creature if it regenerates this way" or another
/// change to the permanent regenerated, which it names as [`Objects::Carried`].
pub(super) const fn changes_the_regenerated(ability: &Ability) -> bool {
    follows_a_shield(ability)
        && matches!(
            ability.body(),
            Behavior::Data(Effect::Modify {
                objects: Objects::Carried,
                ..
            })
        )
}
