//! The check of "the next time one or more [objects] enter this turn, each enters with
//! [counters]" ([`crate::Replacement::next_enter_with_counters`]) or "they enter as copies of [a
//! target]" ([`crate::Replacement::next_enter_as_copies_of`]).

use super::modifications::about_the_object;
use super::{Amount, Checked, Filter, Malformed, Objects, Rewrite, Scope};
use crate::continuous::{Duration, Replaced};

/// "Nontoken creatures you control enter as a copy of enchanted creature", of a static ability
/// ([`crate::Replacement::enter_as_copies_of_host`]), or "creatures you control enter as a copy of
/// this creature" ([`crate::Replacement::enter_as_copies_of_this`]): of what its own permanent is
/// attached to or of that permanent, and of every such object that enters.
pub(super) const fn static_copies(replaces: Replaced, of: Objects) -> Checked {
    if matches!(
        (replaces, of),
        (
            Replaced::Enters {
                not_cast: false,
                ..
            },
            Objects::AttachedTo | Objects::This
        )
    ) {
        Ok(())
    } else {
        Err(Malformed::Copy)
    }
}

impl Scope<'_> {
    /// A lasting replacement of how the next objects that `filter` accepts enter: with a fixed
    /// number of counters or as copies of a target, this turn. The filter asks what the object would be on the battlefield
    /// and whether you would control it.
    pub(super) const fn next_enter(
        self,
        filter: &'static Filter,
        rewrite: Rewrite,
        duration: Duration,
    ) -> Checked {
        if !matches!(duration, Duration::EndOfTurn)
            || !matches!(
                rewrite,
                Rewrite::EntersWithCounters(_, Amount::Fixed(1..))
                    | Rewrite::EnterAsCopyOf(Objects::Target(_))
            )
            || !about_the_object(filter, true)
        {
            return Err(Malformed::NotYet(
                "a replacement of how the next objects enter other than with a fixed number of counters or as copies of a target this turn",
            ));
        }
        if let Rewrite::EnterAsCopyOf(of) = &rewrite
            && let Err(malformed) = self.objects(of)
        {
            return Err(malformed);
        }
        self.filter(filter)
    }
}
