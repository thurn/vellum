//! The amounts that a rule about a set of permanents may compare a stat with, and the number that a
//! permanent's "creatures ... can't attack" may compare power with
//! ([`crate::StatValue::Amount`]), as "Creatures with power greater than the number of cards in
//! your hand can't attack." does.

use crate::continuous::{Governed, RuleChange, When};
use crate::effect::{Comparison, Players};
use crate::filter::{Filter, StatValue};

use super::{Checked, Malformed, Scope};

impl Scope<'_> {
    /// Checks the filter of a rule about a set of permanents ([`Governed::started_group`]) that
    /// compares a stat with an amount, or gives none for any other rule.
    pub(super) const fn compared_group(self, rule: &RuleChange) -> Option<Checked> {
        let Some(filter) = rule.what.started_group() else {
            return None;
        };
        let Some(amount) = filter.reads_amount() else {
            return None;
        };
        Some(if self.counts_as_attackers_are_declared(rule) {
            self.attackers_compared(&filter)
        } else if matches!(self.ability.kind(), crate::AbilityKind::Static) {
            // Only a resolving effect counts it, once, and keeps the number.
            Err(Malformed::StatValue(StatValue::Amount(amount)))
        } else {
            self.set_filter(&filter)
        })
    }

    /// Whether `rule` is a ban on attacking that the rules read for the controller of the
    /// permanent that makes it, counting the amount its filter names each time attackers are
    /// declared (`vellum_rules`' `rule_change::groups`).
    const fn counts_as_attackers_are_declared(self, rule: &RuleChange) -> bool {
        matches!(self.ability.kind(), crate::AbilityKind::Static)
            && matches!(rule.what, Governed::Attack(_))
            && matches!(rule.when, When::Never)
            && matches!(rule.players, Players::You)
    }

    /// Checks `filter`, the creatures of such a ban: one comparison with an amount, itself or as
    /// one part of a conjunction. The reader passes the amount as X, so no other part may read a
    /// chosen value or the enchanted player there.
    const fn attackers_compared(self, filter: &Filter) -> Checked {
        if let Filter::Stat {
            cmp,
            value: value @ StatValue::Amount(amount),
            ..
        } = filter
        {
            return match cmp {
                Comparison::MoreThan
                | Comparison::AtLeast
                | Comparison::AtMost
                | Comparison::LessThan => self.amount(amount),
                Comparison::Equal | Comparison::Prime => Err(Malformed::StatValue(*value)),
            };
        }
        if matches!(
            filter,
            Filter::Whose(Players::Enchanted) | Filter::Owned(Players::Enchanted)
        ) {
            return Err(Malformed::NotYet(
                "the enchanted player beside an amount in a ban on attacking",
            ));
        }
        let Filter::All(filters) = filter else {
            return self.set_filter(filter);
        };
        if filter.stat_values() > 1 {
            return Err(Malformed::TwoStatValues);
        }
        if filter.chosen_values() > 0 {
            return Err(Malformed::ChosenValues);
        }
        let mut i = 0;
        while i < filters.len() {
            if let Err(malformed) = self.attackers_compared(&filters[i]) {
                return Err(malformed);
            }
            i += 1;
        }
        Ok(())
    }
}
