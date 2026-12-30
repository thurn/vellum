//! What the buttons of a pick say.

use vellum_messages::Msg;

use super::Objects;
use crate::prompt::wording::counted;

impl Objects {
    /// What the button that answers with what is picked says with `picked` of them picked.
    pub(super) fn confirm_label(&self, picked: usize) -> Msg {
        if let Some((total, limit)) = self.limit.power(&self.picked) {
            return Msg::prompt_submit_total(total, limit);
        }
        // As the Submit of a crew payment counts the power picked (`RwKoGGUmw2k 23:09.0`).
        if let Some((power, _)) = self.limit.least_power(&self.picked) {
            let power = usize::try_from(power.max(0)).unwrap_or(usize::MAX);
            return counted(&self.confirm, power, self.most);
        }
        if let Some((total, need)) = self.limit.total(&self.picked) {
            return Msg::prompt_submit_total(total, need);
        }
        if (picked > 0 || self.purpose != vellum_engine::card::Purpose::Look)
            && let Some(total) = (self.together.as_ref()).and_then(|all| all.submit(&self.picked))
        {
            return total;
        }
        if let Some(evidence) = &self.evidence {
            return evidence.submit(&self.picked);
        }
        // A browser of one zone at a time may have words of its own.
        if let Some(words) = (self.tabs.as_ref()).and_then(|tabs| tabs.confirm(picked, self.most)) {
            return words;
        }
        let words = if self.most > 1 && !self.several.is_empty() {
            &self.several
        } else {
            &self.confirm
        };
        counted(words, picked, self.most)
    }

    /// What the button that answers with nothing says: where it is a submit, with none picked,
    /// which its message carries.
    pub(super) fn decline_label(&self) -> Msg {
        self.decline.clone()
    }

    /// Arena uses one button when Submit also answers with nothing ("Untap up to two
    /// lands.", `gIhJjyoJ0_M 20:07.0`).
    pub(super) fn submits_none(&self) -> bool {
        !self.may_target
            && self.declines()
            && !self.answers_by_click()
            && counted(&self.confirm, 0, 0) == counted(&self.decline, 0, 0)
    }
}
