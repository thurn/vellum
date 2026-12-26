//! The checks of the terms on which an effect permits a cast.

use super::super::{Checked, Malformed, Scope, both, cast_terms};

#[cfg(doc)]
use crate::effect::Effect;

impl Scope<'_> {
    /// A permission's terms, and the condition it asks of the game.
    pub(in crate::check) const fn permitted(self, terms: &crate::CastTerms) -> Checked {
        match terms.only_if {
            Some(condition) => both(cast_terms(terms), self.condition(condition)),
            None => cast_terms(terms),
        }
    }

    /// [`Scope::permitted`] of a permission under which some spells may be cast free
    /// ([`Effect::PermitCastFreeFor`]). Its other terms name no alternative cost, since a spell is
    /// cast for one (see CR 118.9a).
    pub(in crate::check) const fn permitted_free_for(self, terms: &crate::CastTerms) -> Checked {
        if terms.free
            || terms.instead.is_some()
            || terms.waterbends_mana_value
            || terms.pay_life_mana_value
        {
            return Err(Malformed::CastInstead);
        }
        self.permitted(terms)
    }
}
