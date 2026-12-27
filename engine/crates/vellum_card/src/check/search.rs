//! What a search says of the cards it finds ([`crate::Effect::Search`],
//! [`crate::Effect::SearchZones`]).

use super::{Checked, Filter, Malformed, Scope, both};
use crate::StatValue;
use crate::effect::{Comparison, Operands};

impl Scope<'_> {
    /// The operands of a search. Its filter may compare a stat as "equal to" an amount, which
    /// no other instruction's may ([`Malformed::StatValue`]): "an artifact card with mana value
    /// equal to 1 plus the sacrificed artifact's mana value" (Repurposing Bay).
    pub(super) const fn searches(self, operands: Operands) -> Checked {
        let filter = match operands.filter {
            Some(filter) if filter.stat_values() > 1 => Err(Malformed::TwoStatValues),
            Some(filter) if filter.stat_values() + filter.chosen_values() > 1 => {
                Err(Malformed::ChosenValues)
            }
            Some(filter) => self.found(filter),
            None => Ok(()),
        };
        both(
            filter,
            self.operands(Operands {
                filter: None,
                ..operands
            }),
        )
    }

    /// One term of a search's filter.
    const fn found(self, filter: &Filter) -> Checked {
        if let Filter::Stat {
            cmp: Comparison::Equal | Comparison::AtMost,
            value: StatValue::Amount(amount),
            ..
        } = filter
        {
            return self.amount(amount);
        }
        if let Filter::Not(filter) = filter {
            return self.found(filter);
        }
        let (Filter::All(filters) | Filter::AnyOf(filters)) = filter else {
            return self.filter(filter);
        };
        let mut i = 0;
        while i < filters.len() {
            if let Err(malformed) = self.found(&filters[i]) {
                return Err(malformed);
            }
            i += 1;
        }
        Ok(())
    }
}
