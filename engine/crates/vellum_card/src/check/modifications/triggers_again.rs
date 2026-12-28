//! Checks "that ability triggers an additional time" ([`Governed::TriggersAgain`]).

use super::{Checked, Governed, Malformed, Scope};
use crate::TriggerSources;

impl Scope<'_> {
    /// Whether the filters of "that ability triggers an additional time" can be read.
    pub(super) const fn triggers_again(self, what: Governed) -> Checked {
        let Governed::TriggersAgain {
            sources,
            cause,
            spells,
            another,
        } = what
        else {
            return Ok(());
        };
        if !sources.takes(cause, spells || another) {
            return Err(Malformed::Rules);
        }
        // Only an effect that resolves names the permanents ([`crate::Effect::ChangeRule`]).
        if let TriggerSources::Object(objects) = sources {
            return self.objects(&objects);
        }
        if let Some(filter) = sources.filter()
            && let Err(malformed) = self.filter(filter)
        {
            return Err(malformed);
        }
        if let Some(filter) = cause.filter() {
            return self.filter(filter);
        }
        Ok(())
    }
}
