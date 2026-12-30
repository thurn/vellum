//! A keyword chosen at random: "choose flying or indestructible at random. Blitzwing gains that
//! ability until end of turn".

use super::Ctx;
use super::words::{duration_suffix, keywords, list};
use crate::continuous::Modification;
use crate::effect::ByChoice;

impl Ctx {
    /// "Choose flying or indestructible at random. [Objects] gains that ability until end of turn":
    /// a [`KeywordEffect::ModifyAtRandom`](vellum_card::KeywordEffect::ModifyAtRandom).
    pub(super) fn modify_at_random(&mut self, by: &ByChoice) -> Vec<String> {
        let verb = if self.is_plural(by.objects) {
            "gain"
        } else {
            "gains"
        };
        let choices = self.offered_keywords(by.choices);
        let objects = self.objects(by.objects);
        let after = duration_suffix(by.duration, &self.this);
        vec![
            format!("choose {choices} at random"),
            format!("{objects} {verb} that ability{after}"),
        ]
    }

    /// "Flying or indestructible": the keywords and protections an effect offers.
    pub(super) fn offered_keywords(&mut self, choices: &[Modification]) -> String {
        let offered: Vec<String> = (choices.iter())
            .filter_map(|choice| match choice {
                Modification::AddKeywords(set) => Some(list(&keywords(*set), "and")),
                Modification::AddProtection(from) => {
                    Some(self.protection(*from, super::protection::SaidBy::Resolving))
                }
                _ => None,
            })
            .collect();
        list(&offered, "or")
    }
}
