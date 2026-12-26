//! What an effect may give cards in exile ([`crate::KeywordEffect::GainInExile`]).

use super::Scope;
use super::{Checked, Malformed};
use crate::ZoneSet;
use crate::effect::CardGrant;
use crate::trigger::TriggerEvent;

impl Scope<'_> {
    /// Whether the ability given to cards in exile is one of the face's grants and a kind that the rules match there: a triggered ability that works in exile
    /// alone, on a step or on the last counter of a kind leaving its card.
    pub(super) const fn gained_in_exile(self, given: &CardGrant) -> Checked {
        let (grants, grant) = (self.face.grants, given.grant.index());
        if grant < grants.len() && works_in_exile(&grants[grant]) {
            Ok(())
        } else {
            Err(Malformed::NotYet(
                "an ability gained in exile that is not a trigger there on a step or a last counter",
            ))
        }
    }
}

const fn works_in_exile(ability: &crate::Ability) -> bool {
    let Some(trigger) = ability.trigger() else {
        return false;
    };
    ZoneSet::EXILE.includes(ability.zones())
        && !ability.zones().is_empty()
        && !trigger.delayed
        && matches!(
            trigger.event,
            TriggerEvent::Step(_) | TriggerEvent::LastCounterRemoved(_)
        )
}
