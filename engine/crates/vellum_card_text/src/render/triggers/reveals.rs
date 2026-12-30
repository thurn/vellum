//! The wording of the first draw of a turn revealed by a permanent, and of a permanent that dies
//! or is exiled.

use super::super::Ctx;
use super::super::filters::{Kind, need_not_be_creature};
use super::objects::creature_or_planeswalker;
use crate::trigger::{Subject, Trigger, TriggerEvent};

impl Ctx {
    /// "You may reveal the first card you draw each turn as you draw it. Whenever you reveal an
    /// instant or sorcery card this way".
    pub(super) fn reveals_first_draw(&mut self, trigger: &Trigger) -> String {
        let Subject::A(filter) = trigger.subject else {
            return String::new();
        };
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        format!(
            "you may reveal the first card you draw each turn as you draw it. Whenever you reveal \
             {card} this way"
        )
    }

    /// "Reveal the first card you draw on each of your turns. Whenever you reveal a land card
    /// this way".
    pub(super) fn reveals_first_draw_on_your_turn(&mut self, trigger: &Trigger) -> String {
        let Subject::A(filter) = trigger.subject else {
            return String::new();
        };
        let kind = Kind::Card(None);
        let card = self.noun(filter, kind).indefinite(kind);
        let turns = if trigger.event == TriggerEvent::RevealFirstDrawEachTurn {
            "each turn"
        } else {
            "on each of your turns"
        };
        format!("reveal the first card you draw {turns}. Whenever you reveal {card} this way")
    }

    /// "Dies or is put into exile", with "from the battlefield" where the ability itself has no
    /// condition.
    pub(super) fn dies_or_exiled(&self, trigger: &Trigger) -> String {
        match trigger.subject {
            // An artifact is "put into a graveyard": only creatures and planeswalkers die.
            Subject::A(filter) | Subject::Another(filter) | Subject::ThisOr(filter)
                if need_not_be_creature(&filter) && !creature_or_planeswalker(&filter) =>
            {
                "is put into a graveyard from the battlefield or is put into exile from the \
                 battlefield"
            }
            Subject::This if self.ability.is_some_and(|a| a.condition().is_none()) => {
                "dies or is put into exile from the battlefield"
            }
            _ => "dies or is put into exile",
        }
        .to_owned()
    }
}
