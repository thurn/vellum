//! The text of [`crate::ChoiceEffect::ModifyInChosenOrder`]: "choose creatures you control one
//! at a time until each creature you control has been chosen. Each of those creatures gets +1/+1
//! until end of turn for each creature chosen before it".

use super::Ctx;
use crate::continuous::{Duration, Modification, PtSigns};
use crate::effect::{Amount, Effect, Objects};

impl Ctx {
    /// The two sentences of a choice of `objects` one at a time, with what `then` does to each.
    pub(super) fn in_chosen_order(&mut self, objects: Objects, then: &Effect) -> String {
        let all = self.objects(objects);
        let one = self.one_of_counted(objects);
        // "Choose creatures you control", not "all creatures you control".
        let all = all.strip_prefix("all ").unwrap_or(&all);
        let chosen = format!("choose {all} one at a time until each {one} has been chosen");
        // "Each of those creatures gets +1/+1 until end of turn for each creature chosen
        // before it."
        if let Effect::Modify {
            objects: Objects::Those,
            modifications:
                &[
                    Modification::ModifyPtBy {
                        power: &Amount::ChosenBefore,
                        toughness: &Amount::ChosenBefore,
                        signs: PtSigns::Plus,
                    },
                ],
            duration: Duration::EndOfTurn,
        } = *then
        {
            return format!(
                "{chosen}. Each of those creatures gets +1/+1 until end of turn for each \
                 creature chosen before it"
            );
        }
        let done = self.effect(then).join(" and ");
        format!("{chosen}. Then for each of them in that order, {done}")
    }
}
