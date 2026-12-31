//! A keyword chosen at random: "choose flying or indestructible at random. Blitzwing gains that
//! ability until end of turn".

use super::Ctx;
use super::words::{duration_suffix, keywords, list};
use crate::characteristics::Keywords;
use crate::continuous::Modification;
use crate::effect::{ByChoice, Effect};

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

    /// "Choose flying, first strike, or rampage 3. [Objects] gains that ability until your next
    /// upkeep": a choice of one [`Effect::Modify`] among several that give the same objects one
    /// ability each for as long, at least one of them a granted ability, which
    /// [`Effect::ModifyByChoice`] can't offer.
    pub(super) fn gains_chosen_ability(&mut self, options: &[Effect]) -> Option<Vec<String>> {
        let mut shared = None;
        let mut granted = false;
        for option in options {
            let &Effect::Modify {
                objects,
                modifications: [modification],
                duration,
            } = option
            else {
                return None;
            };
            match modification {
                Modification::Grant(_) => granted = true,
                Modification::AddKeywords(_) => {}
                _ => return None,
            }
            if *shared.get_or_insert((objects, duration)) != (objects, duration) {
                return None;
            }
        }
        let (objects, duration) = shared.filter(|_| granted)?;
        let mut offered = Vec::new();
        for option in options {
            let &Effect::Modify { modifications, .. } = option else {
                return None;
            };
            let said = self.modify(objects, modifications);
            let (_, ability) = said.split_once(" gains ")?;
            offered.push(ability.to_owned());
        }
        let who = self.objects(objects);
        let after = duration_suffix(duration, &self.this);
        Some(vec![
            format!("choose {}", list(&offered, "or")),
            format!("{who} gains that ability{after}"),
        ])
    }

    /// "Choose a basic land type. [Objects] gains landwalk of the chosen type until end of turn":
    /// an [`Effect::ModifyByChoice`] that offers the landwalk of each basic land type.
    pub(super) fn gains_chosen_landwalk(&mut self, by: &ByChoice) -> Option<Vec<String>> {
        let offered = by.choices.iter().try_fold(Keywords::NONE, |all, choice| {
            let &Modification::AddKeywords(set) = choice else {
                return None;
            };
            Some(all.union(set))
        })?;
        let every = Keywords::PLAINSWALK
            .union(Keywords::ISLANDWALK)
            .union(Keywords::SWAMPWALK)
            .union(Keywords::MOUNTAINWALK)
            .union(Keywords::FORESTWALK);
        if by.choices.len() != 5 || offered != every {
            return None;
        }
        let verb = if self.is_plural(by.objects) {
            "gain"
        } else {
            "gains"
        };
        let objects = self.objects(by.objects);
        let after = duration_suffix(by.duration, &self.this);
        Some(vec![
            "choose a basic land type".to_owned(),
            format!("{objects} {verb} landwalk of the chosen type{after}"),
        ])
    }
}
