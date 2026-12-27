//! "Prevent X of that damage, where X is" an amount, or "you may prevent" it.

use crate::continuous::{DamageMatch, Rewrite};
use crate::render::Ctx;
use crate::render::prevention::Dealt;

impl Ctx {
    /// [`Ctx::replaced_damage`] of a rewrite that prevents a counted amount.
    pub(super) fn counted_prevention(&mut self, matching: DamageMatch, by: Rewrite) -> String {
        let dealt = match by {
            Rewrite::MayPreventCounted(amount) => Dealt::PreventedX("you may ", *amount),
            Rewrite::PreventCounted(amount) => Dealt::PreventedX("", *amount),
            _ => unreachable!("only a rewrite that prevents a counted amount comes here"),
        };
        self.replaced_damage(matching, dealt)
    }
}
