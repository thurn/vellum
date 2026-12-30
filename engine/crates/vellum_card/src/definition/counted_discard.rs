//! The card a kicker discards whose mana value the permanent counts as it enters.

use crate::cost::{CastingOption, Chosen, CostAction, CostPart, Measure};
use crate::effect::{Amount, Objects};
use crate::{Replacement, Rewrite};

use super::Face;

impl Face {
    /// The part of the spell's kicker that discards one card, if the permanent it becomes enters
    /// with counters for that card's mana value: "X +1/+1 counters on it, where X is the discarded
    /// card's mana value" ([`Amount::ManaValue`] of [`Objects::Paid`]). The spell keeps the card
    /// for it. Dralnu's Pet.
    pub const fn discard_counted_as_it_enters(&self) -> Option<&'static CostPart> {
        let mut counts = false;
        let mut i = 0;
        while i < self.abilities.len() {
            if let Some(Replacement {
                rewrite:
                    Rewrite::EntersWithCounters(_, amount)
                    | Rewrite::EntersWithCountersAnd(_, amount, _)
                    | Rewrite::EntersWithCountersAndAbility(_, amount, _),
                ..
            }) = self.abilities[i].replacement()
            {
                counts |= matches!(
                    amount,
                    Amount::ManaValue(Objects::Paid(CostAction::Discard))
                );
            }
            i += 1;
        }
        if !counts {
            return None;
        }
        let mut i = 0;
        while i < self.casting.len() {
            if let CastingOption::Kicker { parts, .. } = self.casting[i] {
                let mut j = 0;
                while j < parts.len() {
                    if let CostPart::Chosen(
                        CostAction::Discard,
                        Chosen {
                            measure: Measure::Count(1),
                            ..
                        },
                    ) = &parts[j]
                    {
                        return Some(&parts[j]);
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        None
    }
}
