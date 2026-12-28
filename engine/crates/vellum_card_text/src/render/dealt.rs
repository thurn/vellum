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
    /// among the copies without paying their mana costs".
    pub(super) fn copies_within_total(
        &mut self,
        player: Players,
        cards: Objects,
        terms: CastTerms,
        most: CastBudget,
    ) -> Option<Vec<String>> {
        if !most.copy || most.spells != CastBudget::ANY_NUMBER || !terms.free {
            return None;
        }
        let total = most.total_mana_value?;
        let what = if cards == Objects::Those {
            "those cards".to_owned()
        } else {
            self.objects(cards)
        };
        self.may = true;
        let cast = self.clause(player, ("cast", "casts"), |_| {
            format!(
                "any number of spells with total mana value {total} or less from among the copies \
                 without paying their mana costs"
            )
        });
        Some(vec![format!("copy {what}"), cast])
    }
}
