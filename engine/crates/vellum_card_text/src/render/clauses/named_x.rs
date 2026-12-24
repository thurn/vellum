//! An amount said once as X because two instructions in a row read it.

use super::super::Ctx;
use super::super::filters::Kind;
use super::super::words::number;
use super::prefix;
use crate::effect::{Amount, Comparison, Condition, Effect, Objects, Players};

impl Ctx {
    /// "Put X +1/+1 counters on target attacking creature, where X is the number of permanents
    /// you've sacrificed this turn. If X is three or more, that creature gains lifelink until end
    /// of turn" (Obsessive Pursuit): counters by an amount, and then a condition on that same
    /// amount. `None` for any other instructions.
    pub(super) fn counters_named_x(&mut self, effects: &[Effect]) -> Option<Vec<String>> {
        let [
            Effect::AddCounters {
                objects,
                kind,
                count,
            },
            Effect::If {
                condition: Condition::Compare(read, comparison, Amount::Fixed(n)),
                then,
                otherwise: None,
            },
        ] = effects
        else {
            return None;
        };
        if read != count || matches!(count, Amount::Fixed(_) | Amount::X) {
            return None;
        }
        let n = number(*n);
        let compared = match comparison {
            Comparison::AtLeast => format!("{n} or more"),
            Comparison::AtMost => format!("{n} or less"),
            Comparison::Equal => n,
            Comparison::LessThan => format!("less than {n}"),
            Comparison::MoreThan => format!("more than {n}"),
            Comparison::Prime => "a prime number".to_owned(),
        };
        let put = self.clause(Players::You, ("put", "puts"), |c| {
            let on = c.each_of(*objects);
            let amount = c.amount(*count);
            format!("X {} counters on {on}, where X is {amount}", kind.name())
        });
        let mut clauses = vec![put];
        let named = if let Objects::Target(target) = *objects
            && !self.target_is_plural(target)
        {
            (self.targets.get(target.index()).copied())
                .map(|spec| self.noun(spec.filter, Kind::Permanent).that_one_of())
        } else {
            None
        };
        let mut more = self.effect(then);
        // The condition is about X, so what comes after it names the target again.
        if let (Some(named), Some(first)) = (named, more.first_mut())
            && let Some(rest) = first.strip_prefix("it ")
        {
            *first = format!("{named} {rest}");
        }
        prefix(&mut more, &format!("if X is {compared}, "));
        clauses.extend(more);
        Some(clauses)
    }
}
