//! Recognizing a backup ability, which the `backup` phrase composes from other vocabulary.

use super::{Ability, Behavior};
use crate::continuous::{Duration, Modification};
use crate::counter::CounterKind;
use crate::effect::{Amount, Effect, Objects};
use crate::trigger::{Subject, TriggerEvent};

impl Ability {
    /// The N of "backup N" and what it grants, if this is a backup ability ([CR 702.165a]):
    /// "“Backup N” means “When this creature enters, put N +1/+1 counters on target creature. If
    /// that's another creature, it also gains the non-backup abilities of this creature printed
    /// below this one until end of turn.”" It is told by its form, which
    /// [`crate::phrases::backup`] of [`crate::phrases::backup_effects`] gives it.
    ///
    /// [CR 702.165a]: https://yawgatog.com/resources/magic-rules/#R702165a
    pub const fn as_backup(&self) -> Option<(u8, &'static [Modification])> {
        let Behavior::Data(Effect::Sequence(
            [
                Effect::AddCounters {
                    objects: Objects::Target(first),
                    kind: CounterKind::PlusOne,
                    count: Amount::Fixed(n),
                },
                Effect::Modify {
                    objects: Objects::Other(Objects::Target(second)),
                    modifications,
                    duration: Duration::EndOfTurn,
                },
            ],
        )) = self.body()
        else {
            return None;
        };
        let enters = match self.trigger() {
            Some(trigger) => {
                matches!(trigger.event, TriggerEvent::Enters)
                    && matches!(trigger.subject, Subject::This)
            }
            None => false,
        };
        if enters && first.index() == 0 && second.index() == 0 && *n != 0 {
            Some((*n, modifications))
        } else {
            None
        }
    }
}
