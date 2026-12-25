//! The check of "the next time one or more [objects] enter this turn, each enters with
//! [counters]" ([`crate::Replacement::next_enter_with_counters`]).

use super::modifications::about_the_object;
use super::{Amount, Checked, Filter, Malformed, Rewrite, Scope};
use crate::continuous::Duration;

impl Scope<'_> {
    /// A lasting replacement of how the next objects that `filter` accepts enter: with a fixed
    /// number of counters, this turn. The filter asks what the object would be on the battlefield
    /// and whether you would control it.
    pub(super) const fn next_enter(
        self,
        filter: &'static Filter,
        rewrite: Rewrite,
        duration: Duration,
    ) -> Checked {
        if !matches!(duration, Duration::EndOfTurn)
            || !matches!(rewrite, Rewrite::EntersWithCounters(_, Amount::Fixed(1..)))
            || !about_the_object(filter, true)
        {
            return Err(Malformed::NotYet(
                "a replacement of how the next objects enter other than with a fixed number of counters this turn",
            ));
        }
        self.filter(filter)
    }
}
