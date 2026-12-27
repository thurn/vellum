//! Damage that can't be prevented: "it deals 10 damage to that permanent or player and the damage
//! can't be prevented", and the prohibition "damage can't be prevented".

use super::Ctx;
use super::filters::Kind;
use super::prevention::{asks_for_creatures, damage_kind};
use crate::effect::{Amount, Recipients};
use crate::filter::Filter;

impl Ctx {
    /// "It deals 10 damage to that permanent or player and the damage can't be prevented."
    pub(super) fn deal_unpreventable_damage(
        &mut self,
        to: Recipients,
        amount: Amount,
    ) -> Vec<String> {
        let mut clauses = self.deal_damage(to, amount);
        if let Some(last) = clauses.last_mut() {
            // The instruction before named "any target", which may be a player. The marks around
            // what names an object ([`Ctx::naming`]) are no ASCII characters.
            if let Some((_, to)) = last.rsplit_once(" damage to ")
                && to.chars().filter(char::is_ascii).eq("it".chars())
            {
                last.truncate(last.len() - to.len());
                last.push_str("that permanent or player");
            }
            last.push_str(" and the damage can't be prevented");
        }
        clauses
    }

    /// A prohibition may apply to every source or only the ones the rule names.
    pub(super) fn unpreventable(&mut self, combat_only: bool, source: Option<Filter>) -> String {
        let damage = damage_kind(combat_only.then_some(true));
        let by = source.map_or_else(String::new, |filter| {
            format!(" that would be dealt by {}", self.damage_sources(filter))
        });
        format!("{damage}{by} can't be prevented")
    }

    /// "By creatures" and "by artifact creatures", but "by artifact sources", and "by this
    /// creature" where the filter names the objects themselves.
    pub(super) fn damage_sources(&mut self, source: Filter) -> String {
        if let Filter::OneOf(objects) = source {
            return self.objects(*objects);
        }
        let kind = if asks_for_creatures(source) {
            Kind::Permanent
        } else {
            Kind::Source
        };
        self.noun(source, kind).plural(kind)
    }
}
