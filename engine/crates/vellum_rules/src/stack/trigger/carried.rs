//! The X of a triggered ability: the number that its event carried.
//!
//! Implements: none. The trigger module declares the rules of triggered abilities.

use super::{GameTable, Layout, PendingTrigger, TriggerEvent, ability};
use crate::card::Ability;
use crate::table::Capability;

/// The X of a triggered ability, captured as it triggered: an enters ability's X is its
/// spell's ([CR 107.3m]): "If an object's enters-the-battlefield triggered ability or replacement
/// effect refers to X, and the spell that became that object as it resolved had a value of X
/// chosen for any of its costs, the value of X for that ability is the same as the value of X
/// for that spell". A "becomes monstrous" ability's is the monstrosity's (see CR 701.37c), a "when
/// this is turned face up" ability's is the X chosen for that cost (see CR 702.168e), and a
/// "when you cycle" ability's is the X paid in the cycling cost (see CR 702.29c), and a
/// "when you cast this spell" ability's is the spell's own X (see CR 107.3i). An unpaid
/// cumulative upkeep's is its "where X is", taken before the sacrifice. That of an
/// ability whose target is compared with the number it carries, as "target permanent with mana
/// value X or less" of a reflexive ability is, is that number ([`bounds_by_carried`]). Zero for
/// any other. Its intervening "if" reads the same X as it triggers as its stack entry does as it
/// resolves, as ravenous's "if X is 5 or more" does.
///
/// [CR 107.3m]: https://yawgatog.com/resources/magic-rules/#R1073m
#[inline]
pub(crate) fn trigger_x<L: Layout>(t: &GameTable, tr: &PendingTrigger<L>) -> L::Count {
    if vellum_kernel::Number::is_zero(tr.info.amount) {
        return tr.info.amount;
    }
    carried_x(t, tr)
}

/// [`trigger_x`] for a trigger that carries a nonzero amount, out of line: most triggers carry
/// none.
#[cold]
#[inline(never)]
fn carried_x<L: Layout>(t: &GameTable, tr: &PendingTrigger<L>) -> L::Count {
    let carries_x = (ability(t, &tr.of).trigger()).is_some_and(|trigger| {
        trigger.is_this(TriggerEvent::Enters)
            || trigger.is_this(TriggerEvent::EntersUntapped)
            || (matches!(
                trigger.event,
                TriggerEvent::EntersFrom(_) | TriggerEvent::EntersFromOrCastFrom(_)
            ) && matches!(trigger.subject, vellum_card::Subject::This))
            || trigger.is_this(TriggerEvent::BecomesMonstrous)
            || trigger.is_this(TriggerEvent::TurnedFaceUp)
            || trigger.event == TriggerEvent::Cycles
            || trigger.event == TriggerEvent::CumulativeUpkeepUnpaid
            || trigger.is_this(TriggerEvent::Casts)
    });
    if carries_x || bounds_by_carried(t, ability(t, &tr.of)) {
        tr.info.amount
    } else {
        <L::Count as vellum_kernel::Number>::ZERO
    }
}

/// Whether a target of `ability`, or of one of its modes, is compared with the number the ability
/// carries ([`vellum_card::Amount::Carried`], the permanents counted as its source left or the
/// players attacked), which the choice of targets reads as its X (`casting::targets::amounts`).
fn bounds_by_carried(t: &GameTable, ability: &Ability) -> bool {
    use vellum_card::Amount;
    if !t.can(Capability::BoundsTargets) {
        return false;
    }
    let modes = ability.modes().into_iter().flat_map(|modal| modal.modes);
    (ability.targets().iter())
        .chain(modes.flat_map(|mode| mode.targets))
        .any(|spec| {
            matches!(
                spec.filter.reads_amount(),
                Some(Amount::Carried | Amount::WerePermanents(_) | Amount::PlayersAttacked)
            )
        })
}
