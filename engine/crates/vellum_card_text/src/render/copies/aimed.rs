//! The rules text of new targets for a spell or ability that is aimed at someone.

use super::super::Ctx;
use crate::effect::{Condition, Effect};
use crate::filter::Filter;
use crate::{StackEffect, TargetChange};

impl Ctx {
    /// "Choose new targets for target spell or ability if it's controlled by the chosen player and if
    /// it targets you or a permanent you control": the instruction said before what it asks of the
    /// spell or ability as it resolves ([`Filter::Targets`] in a condition).
    pub(in crate::render) fn retargeted_if_aimed(
        &mut self,
        condition: Condition,
        then: &Effect,
        otherwise: Option<&Effect>,
    ) -> Option<Vec<String>> {
        let (
            Condition::Is(
                asked,
                Filter::All(
                    [
                        Filter::Whose(players),
                        Filter::Targets { what, only: false },
                    ],
                ),
            ),
            &Effect::OnStack(StackEffect::ChangeTargets {
                of,
                how: TargetChange::ChooseNew,
            }),
            None,
        ) = (condition, then, otherwise)
        else {
            return None;
        };
        if asked != of {
            return None;
        }
        let whom = self.one_recipient(**what);
        let player = self.player(**players);
        Some(vec![format!(
            "choose new targets for {} if it's controlled by {player} and if it targets {whom}",
            self.objects(of)
        )])
    }
}
