//! "That ability triggers an additional time" ([`crate::Governed::TriggersAgain`]), and "don't cause
//! abilities to trigger" ([`crate::Governed::EnteringCausesNoTriggers`]).

use super::super::Ctx;
use super::super::filters::Kind;
use crate::continuous::{TriggerCause, TriggerSources};
use crate::filter::Filter;

impl Ctx {
    /// "If a triggered ability of an Ally you control triggers, that ability triggers an
    /// additional time.", or with a cause, "If a permanent entering the battlefield causes a
    /// triggered ability of a permanent you control to trigger, that ability triggers an
    /// additional time."
    pub(super) fn triggers_again(
        &mut self,
        sources: TriggerSources,
        cause: TriggerCause,
    ) -> String {
        let source = match sources {
            TriggerSources::Permanents(filter) => self
                .noun(filter, Kind::Permanent)
                .indefinite(Kind::Permanent),
            TriggerSources::ThisOrAttached(filter) => {
                let attached = self
                    .noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!("{} or {attached} attached to it", self.this)
            }
            TriggerSources::ThisOrYourEmblem => format!("{} or an emblem you own", self.this),
        };
        let cause = match cause {
            TriggerCause::Any => {
                return format!(
                    "if a triggered ability of {source} triggers, that ability triggers an \
                     additional time"
                );
            }
            TriggerCause::PermanentEntering(filter) => {
                let entering = self
                    .noun(*filter, Kind::Permanent)
                    .indefinite(Kind::Permanent);
                format!("{entering} entering the battlefield")
            }
            TriggerCause::CreatureDying => "a creature dying".to_owned(),
            TriggerCause::CreatureAttacking => "a creature attacking".to_owned(),
        };
        format!(
            "if {cause} causes a triggered ability of {source} to trigger, that ability triggers \
             an additional time"
        )
    }

    /// "Artifacts and creatures entering don't cause abilities to trigger."
    /// ([`crate::Governed::EnteringCausesNoTriggers`]).
    pub(super) fn entering_is_silent(&mut self, filter: Filter) -> String {
        let entering = self.noun(filter, Kind::Permanent).plural(Kind::Permanent);
        format!("{entering} entering don't cause abilities to trigger")
    }
}
