//! Builders for what each player does apart: what each loses to a destroy or sacrifices.

use crate::effect::{ChoiceEffect, Effect, Players};
use crate::filter::Filter;

/// [`ChoiceEffect::SacrificeByFilters`]: "[players] sacrifices a [filter] and a [filter] of
/// their choice".
pub const fn sacrifice_by_filters(players: Players, filters: &'static [Filter]) -> Effect {
    Effect::Choice(ChoiceEffect::SacrificeByFilters { players, filters })
}

/// [`ChoiceEffect::RevealForDestroyed`], after an instruction that destroys: "For each
/// permanent destroyed this way, its controller reveals cards from the top of their library
/// until [a `matching` card] is revealed and exiles that card. Those players put the exiled
/// cards onto the battlefield, then shuffle."
pub const fn reveal_for_destroyed(matching: Filter) -> Effect {
    Effect::Choice(ChoiceEffect::RevealForDestroyed { matching })
}
