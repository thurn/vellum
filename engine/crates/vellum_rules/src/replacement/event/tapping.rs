//! Tapping and untapping a permanent, which every mana payment and every untap goes through.
//!
//! Implements: none. Runs tapping and untapping through the pipeline's settle step.

use super::{Sink, settle};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::{Capability, GameTable};
use vellum_kernel::event::{Event, EventKind, Listens};
use vellum_kernel::fired_together::{FiredTogether, Taps};
use vellum_kernel::reference::Permanent;

/// Taps or untaps a permanent.
///
/// see [CR 701.26a](https://yawgatog.com/resources/magic-rules/#R70126a): "To tap a permanent,
/// turn it sideways from an upright position. Only untapped permanents can be tapped."
///
/// see [CR 701.26b](https://yawgatog.com/resources/magic-rules/#R70126b): "To untap a permanent,
/// rotate it back to the upright position from a sideways position. Only tapped permanents
/// can be untapped."
// Inline: every mana payment taps through here, and out of line it cost the rollout
// benchmark about a million instructions more than inlined into its callers.
#[inline]
pub(crate) fn set_tapped<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    tapped: bool,
) -> Result<(), Full> {
    set_tapped_by(s, t, sink, permanent, tapped, None)
}

/// [`set_tapped`], naming the player who taps the permanent, where that is not always its
/// controller: "whenever you tap an untapped creature an opponent controls"
/// ([`crate::card::TriggerEvent::Taps`]).
#[inline]
pub(crate) fn set_tapped_by<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    tapped: bool,
    by: Option<Seat>,
) -> Result<(), Full> {
    if s.object(permanent.slot()).is_tapped() == tapped {
        return Ok(());
    }
    if tapped {
        crate::objects::face_down::before_use(s, t, sink, permanent.slot())?;
    }
    // See CR 611.2b: an ability's "for as long as [it] remains tapped" is over once it untaps, even
    // before the ability resolves.
    if !tapped && t.can(Capability::BoundDurations) && !s.stack().is_empty() {
        s.note_source_untapped(permanent.slot());
    }
    let mut e = s.set_tapped(permanent, tapped);
    if let Event::Tap { by: tapper, .. } = &mut e {
        *tapper = by;
    }
    settle(s, t, sink, e)
}

/// Taps a permanent as part of the event in progress: one of the attackers declared, of what one
/// instruction taps or of what the payment of one cost taps. An ability that triggers when "one
/// or more" permanents become tapped triggers once for all of them ([`State::end_event`] says
/// where the event ends), and for one that [`set_tapped`] taps, once for it alone.
#[inline]
pub(crate) fn tap_together<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    tap_together_by(s, t, sink, permanent, None)
}

/// [`tap_together`], naming the player who taps the permanent ([`set_tapped_by`]).
#[inline]
pub(crate) fn tap_together_by<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
    by: Option<Seat>,
) -> Result<(), Full> {
    let heard = t.listens_anywhere().hears(EventKind::TappedTogether);
    if heard {
        s.set_taps(Taps::Together);
    }
    set_tapped_by(s, t, sink, permanent, true, by)?;
    if heard {
        s.set_taps(Taps::Alone);
    }
    Ok(())
}

/// Taps a creature declared as an attacker, together with the others ([`tap_together`]). An
/// ability that triggers when a creature becomes tapped "if it isn't being declared as an
/// attacker" ([`crate::card::TriggerEvent::BecomesTappedNotAttacking`]) passes this tap over.
#[inline]
pub(crate) fn tap_attacker<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    let either = Listens::event(EventKind::TappedTogether).union(Listens::event(EventKind::Tapped));
    let heard = t.listens_anywhere().intersects(either);
    if heard {
        s.set_taps(Taps::Attacking);
    }
    set_tapped(s, t, sink, permanent, true)?;
    if heard {
        s.set_taps(Taps::Alone);
    }
    Ok(())
}

/// Leaves the event in progress, for an event of its own that interrupts it, as a mana ability
/// activated while a cost is paid does. An ability that triggers when "one or more" permanents
/// change may trigger on both. [`resume`] goes back to it.
#[inline]
pub(crate) fn interrupt<L: Layout>(s: &mut State<L>, t: &GameTable) -> Option<FiredTogether<L>> {
    let heard = t.listens_anywhere().intersects(FiredTogether::<L>::KINDS);
    heard.then(|| s.begin_event_within())
}

/// Goes back to the event that [`interrupt`] left.
#[inline]
pub(crate) fn resume<L: Layout>(s: &mut State<L>, outer: Option<FiredTogether<L>>) {
    if let Some(outer) = outer {
        s.resume_event(outer);
    }
}

/// Runs `body` as an event of its own ([`interrupt`]), such as the permanents that one
/// destruction regenerates.
#[inline]
pub(crate) fn as_one_event<L: Layout, R>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    body: impl FnOnce(&mut State<L>, &mut Sink<L>) -> Result<R, Full>,
) -> Result<R, Full> {
    let outer = interrupt(s, t);
    let done = body(s, sink);
    resume(s, outer);
    done
}

/// Untaps a permanent, unless a stun counter comes off it instead (see CR 122.1d). Every
/// untap goes through here: the untap step's, and an effect's. Paying a cost taps through
/// [`set_tapped`] alone, so a game with no stun counters pays one capability test per untap.
#[inline]
pub(crate) fn untap<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    permanent: Permanent<L>,
) -> Result<(), Full> {
    // Nothing replaces an untap that can't happen, so no stun counter comes off (see CR 614.17).
    if crate::continuous::rule_change::cant_untap(s, t, permanent.slot()) {
        return Ok(());
    }
    if t.can(Capability::Stun)
        && s.object(permanent.slot()).is_tapped()
        && crate::zones::counters::stun_instead_of_untap(s, t, sink, permanent)?
    {
        return Ok(());
    }
    set_tapped(s, t, sink, permanent, false)
}
