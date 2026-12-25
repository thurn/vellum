//! How the next permanents to enter do so ([`Replaced::NextEnter`]).

use super::{Replaced, Replacement, Rewrite};
use crate::counter::CounterKind;
use crate::effect::Amount;
use crate::filter::Filter;

impl Replacement {
    /// "The next time one or more [objects] enter this turn, each enters with [n] additional [kind]
    /// counters on it" ([CR 614.1c]): "Effects that read “[This permanent] enters with . . . ,”
    /// “As [this permanent] enters . . . ,” or “[This permanent] enters as . . . ” are replacement
    /// effects." It is started by [`crate::Effect::ReplaceUntil`] and never a static ability. It
    /// applies to every such object of the first event that has one, and that event ends it. The
    /// filter is read for "you", the controller of the spell or ability that started it, of the
    /// object as it would exist on the battlefield (see CR 614.12). The amount is
    /// [`Amount::Fixed`].
    ///
    /// [CR 614.1c]: https://yawgatog.com/resources/magic-rules/#R6141c
    pub const fn next_enter_with_counters(
        objects: &'static Filter,
        kind: CounterKind,
        n: &'static Amount,
    ) -> Replacement {
        Replacement {
            replaces: Replaced::NextEnter(objects),
            rewrite: Rewrite::EntersWithCounters(kind, n),
        }
    }

    /// The filter of the objects that a replacement started by [`crate::Effect::ReplaceUntil`] is
    /// about: those put into a zone, given counters or entering.
    pub(crate) const fn lasting_objects(&self) -> Option<&'static Filter> {
        if let Replaced::PutInto(filter, _)
        | Replaced::NextEnter(filter)
        | Replaced::Enters {
            objects: filter, ..
        }
        | Replaced::Counters {
            objects: filter, ..
        } = self.replaces
        {
            Some(filter)
        } else {
            None
        }
    }
}
