//! Control of permanents dealt out among opponents ([`ChoiceEffect::DistributeControlToOpponents`]),
//! copies cast within a total mana value ([`CastBudget::ANY_NUMBER`]) and the note of the mana that
//! paid for an ability.
//!
//! [`ChoiceEffect::DistributeControlToOpponents`]: crate::ChoiceEffect::DistributeControlToOpponents

use super::Ctx;
use crate::CastBudget;
use crate::effect::{CastTerms, Objects, Players};

/// What [`crate::KeywordEffect::NoteManaSpent`] says.
pub(super) const NOTES_MANA: &str = "note the type of mana spent to pay this activation cost";

/// What [`crate::KeywordEffect::NoteManaAmountSpent`] says.
pub(super) const NOTES_AMOUNT: &str =
    "note the type and amount of mana spent to pay this activation cost";

impl Ctx {
    /// "For each of those permanents, choose a different opponent. Each opponent gains control of
    /// the permanent for which they were chosen".
    pub(super) fn dealt_control(&mut self, objects: Objects) -> String {
        let each = self.each_of(objects);
        self.plural = true;
        format!(
            "for {each}, choose a different opponent. Each opponent gains control of the permanent \
             for which they were chosen"
        )
    }

    /// "Copy those cards. You may cast any number of spells with total mana value 6 or less from
    /// among the copies without paying their mana costs". Or, with no copies, "you may cast any number
    /// of spells from among those cards with total mana value X or less ..."
    /// ([`CastBudget::within_x`]).
    pub(super) fn copies_within_total(
        &mut self,
        player: Players,
        cards: Objects,
        terms: CastTerms,
        most: CastBudget,
    ) -> Option<Vec<String>> {
        if most.within_x && terms.free {
            self.may = true;
            let cast = self.clause(player, ("cast", "casts"), |c| {
                format!(
                    "any number of spells from among {} with total mana value X or less without \
                     paying their mana costs",
                    c.objects(cards)
                )
            });
            return Some(vec![cast]);
        }
        if !most.copy || !terms.free {
            return None;
        }
        // "Any number of spells with total mana value N or less", or "up to three of the copies".
        let which = match most.total_mana_value {
            Some(total) if most.spells == CastBudget::ANY_NUMBER => {
                format!("any number of spells with total mana value {total} or less from among the")
            }
            None if most.spells != CastBudget::ANY_NUMBER => {
                format!("up to {} of the", super::words::number(most.spells))
            }
            _ => return None,
        };
        let what = if cards == Objects::Those {
            "those cards".to_owned()
        } else {
            self.objects(cards)
        };
        self.may = true;
        let cast = self.clause(player, ("cast", "casts"), |_| {
            format!("{which} copies without paying their mana costs")
        });
        Some(vec![format!("copy {what}"), cast])
    }
}
