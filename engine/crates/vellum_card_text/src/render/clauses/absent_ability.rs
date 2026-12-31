//! "If it doesn't have "[ability]," it gains that ability."

use super::super::Ctx;
use crate::continuous::Modification;
use crate::effect::{Condition, Effect};

impl Ctx {
    /// An ability given only to an object without it ([`Condition::HasGranted`]): the condition
    /// quotes the ability, and the instruction calls it "that ability".
    pub(super) fn gained_if_absent(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let Condition::Not(&Condition::HasGranted { object, ability }) = condition else {
            return None;
        };
        let Effect::Modify {
            objects,
            modifications: [Modification::Grant(given)],
            duration: crate::Duration::Indefinite,
        } = *then
        else {
            return None;
        };
        if objects != object || *given != ability || otherwise.is_some() {
            return None;
        }
        let quoted = self.granted(ability);
        let quoted = quoted.strip_suffix(".\"")?;
        Some(vec![format!(
            "if it doesn't have {quoted},\" it gains that ability"
        )])
    }
}
