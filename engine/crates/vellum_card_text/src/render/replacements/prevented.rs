//! "Prevent X of that damage, where X is" an amount, or "you may prevent" it.

use crate::continuous::{DamageMatch, Rewrite};
use crate::effect::{Objects, Recipients};
use crate::render::Ctx;
use crate::render::filters::Kind;
use crate::render::prevention::Dealt;

impl Ctx {
    /// [`Ctx::replaced_damage`] of a rewrite that prevents a counted amount.
    pub(super) fn counted_prevention(&mut self, matching: DamageMatch, by: Rewrite) -> String {
        let dealt = match by {
            Rewrite::MayPreventCounted(amount) => Dealt::PreventedX("you may ", *amount),
            Rewrite::PreventCounted(amount) | Rewrite::PreventCountedPerSource(amount) => {
                Dealt::PreventedX("", *amount)
            }
            _ => unreachable!("only a rewrite that prevents a counted amount comes here"),
        };
        let text = self.replaced_damage(matching, dealt);
        if let (
            Rewrite::PreventCountedPerSource(_),
            Some(to @ Recipients::Both(players, Objects::All { filter, .. })),
        ) = (by, matching.to)
        {
            // All that one source deals: "to you and/or one or more creatures you control".
            let each = format!(" to {}", self.one_recipient(to));
            let player = self.one_recipient(Recipients::Players(players));
            let permanents = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
            let all = format!(" to {player} and/or one or more {permanents}");
            return text.replacen(&each, &all, 1);
        }
        text
    }
}
