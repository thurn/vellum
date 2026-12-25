//! The untap step's turn-based action: which permanents untap, together, as it begins.
//!
//! Implements: CR 502.3

use vellum_card::{Governed, Objects};
use vellum_kernel::rule_changes::RuleKind;

use super::{untap_choice, untap_limit};
use crate::bitboard::Bitboard;
use crate::combat;
use crate::continuous::{layers, rule_change};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::objects::phasing;
use crate::replacement::event::{self, EventKind, Sink};
use crate::stack::trigger;
use crate::state::{ObjectMarks, State};
use crate::table::{Capability, GameTable};

/// Untaps the active player's permanents
/// ([CR 502.3](https://yawgatog.com/resources/magic-rules/#R5023)): "the active player
/// determines which permanents they control will untap. Then they untap them all
/// simultaneously." Their events are kept as one group. The rule also says "effects can
/// keep one or more of a player's permanents from untapping". Where the active player has a
/// permanent they may choose not to untap, the choice is asked first
/// ([`untap_choice`]), and then, where a rule lets them untap only some of their permanents,
/// which those are ([`untap_limit`]). The untaps wait for the answers: returns whether they do.
pub(super) fn untap<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<bool, Full> {
    phasing::untap_step(s, t, sink)?;
    if !t.rules_of(RuleKind::MayStayTapped).is_empty() && untap_choice::ask(s, t) {
        return Ok(true);
    }
    let Some(kept) = untap_limit::settle(s, t, sink, Bitboard::EMPTY)? else {
        return Ok(true);
    };
    untap_permanents(s, t, sink, kept)?;
    Ok(false)
}

/// Untaps the active player's permanents together but those in `kept`, which the active
/// player chose to keep tapped or a limit keeps tapped, and those a rule or effect keeps tapped (see CR 502.3).
pub(super) fn untap_permanents<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    kept: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let others = if t.rules_of(RuleKind::UntapsInOthersStep).is_empty() {
        Bitboard::EMPTY
    } else {
        untapping_with_the_active_player(s, t)
    };
    // What "whenever you untap one or more permanents during your untap step" is asked about.
    let tapped = (t.listens_anywhere().hears(EventKind::UntappedInStep)).then(|| tapped(s));
    sink.together();
    let untapped = if kept.is_empty()
        && t.rules_of(RuleKind::StaysTapped).is_empty()
        && !t.can(Capability::SkipsUntap)
    {
        untap_all::<L, false>(s, t, sink, Bitboard::EMPTY, false)
    } else {
        untap_restricted(s, t, sink, kept)
    };
    let untapped = untapped.and_then(|()| untap_others(s, t, sink, others));
    sink.apart();
    untapped?;
    if let Some(tapped) = tapped {
        layers::refresh(s, t, sink)?;
        trigger::untapped_together(s, t, tapped)?;
    }
    if <L::Multiplicity as vellum_kernel::stacks::TokenMultiplicity>::SUPPORTED
        && t.batches()
        && (s.has_stacks() || s.battlefield().len() > 32)
    {
        layers::refresh(s, t, sink)?;
        s.coalesce_tokens(|state, slot| {
            crate::zones::tokens::stack::merge_policy(t, &state.copiable(slot))
        });
    }
    Ok(())
}

/// The active player's tapped permanents, before anything untaps.
#[cold]
#[inline(never)]
fn tapped<L: Layout>(s: &State<L>) -> Bitboard<L::Slot> {
    let active = s.turn().active();
    let mut tapped = Bitboard::EMPTY;
    for &slot in s.battlefield() {
        if s.controller(slot) == active && s.object(slot).is_tapped() {
            tapped.insert(slot);
        }
    }
    tapped
}

/// The permanents of other players that untap in the active player's untap step, as "Untap this
/// artifact during each other player's untap step." says (see [CR 502.3]): "Then they untap them
/// all simultaneously." Found before anything untaps, with the active player's own. What keeps
/// a permanent tapped "during its controller's untap step" says nothing of this one.
///
/// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
#[cold]
#[inline(never)]
fn untapping_with_the_active_player<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    let active = s.turn().active();
    let mut others = Bitboard::EMPTY;
    for (maker, id, you) in rule_change::makers(s, t, RuleKind::UntapsInOthersStep) {
        let Governed::UntapDuringUntapStepOf { objects, players } = t.rule(id).what else {
            unreachable!("a rule change of the kind that untaps in another player's untap step");
        };
        if !crate::filter::is_for(&players, active, you) {
            continue;
        }
        if let Objects::All { filter, .. } = objects {
            let words = s.words_of(maker);
            for &slot in s.battlefield() {
                if filter.matches(s, t, slot, you, &words) {
                    others.insert(slot);
                }
            }
        } else {
            others.insert(maker);
        }
    }
    others
}

/// Untaps the permanents [`untapping_with_the_active_player`] found, in the group of the active
/// player's own.
fn untap_others<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    others: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if others.is_empty() {
        return Ok(());
    }
    let mut i = 0;
    while i < s.battlefield().len() {
        let slot = s.battlefield()[i];
        if others.contains(slot)
            && let Some(permanent) = s.permanent_at(slot)
        {
            event::untap(s, t, sink, permanent)?;
        }
        i += 1;
    }
    Ok(())
}

/// [`untap_all`] in a game where a rule or effect can keep a permanent tapped, or the active
/// player chose to keep some tapped (`kept`): a permanent's
/// own "doesn't untap during your untap step", an effect's "doesn't untap during its
/// controller's untap step for as long as ..." ([`locked_apart`]), or a mark from
/// "doesn't untap during its controller's next untap step" ([`skip_marked_untaps`]).
#[cold]
#[inline(never)]
fn untap_restricted<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    kept: Bitboard<L::Slot>,
) -> Result<(), Full> {
    let mut skipped = kept;
    if t.can(Capability::SkipsUntap) {
        skipped |= skip_marked_untaps(s);
        // An exerted permanent skips the untap step of the player who exerted it
        // (see CR 701.43a).
        skipped |= combat::attack_choices::skip_exerted_untaps(s);
    }
    let stays_tapped = !t.rules_of(RuleKind::StaysTapped).is_empty();
    if stays_tapped {
        skipped |= locked_apart(s, t);
    }
    untap_all::<L, true>(s, t, sink, skipped, stays_tapped)
}

/// The active player's permanents that an effect or another permanent keeps tapped in this untap
/// step, as "That creature doesn't untap during its controller's untap step for as long as ..."
/// and "Islands don't untap during their controllers' untap steps." do ([CR 502.3]): "Then they
/// untap them all simultaneously." So the set is found before anything untaps: a lock whose
/// source untaps in this same step still keeps its permanent tapped in it, and ends at the next
/// state-based check.
///
/// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
fn locked_apart<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    let active = s.turn().active();
    let mut locked = Bitboard::EMPTY;
    for &slot in s.battlefield() {
        if s.controller(slot) == active
            && s.object(slot).is_tapped()
            && rule_change::untap_lock_apart(s, t, slot)
        {
            locked.insert(slot);
        }
    }
    locked
}

/// The active player's permanents that the effect "doesn't untap during its controller's
/// next untap step" keeps tapped in this one ([CR 502.3]): "Normally, all of a player's
/// permanents untap, but effects can keep one or more of a player's permanents from
/// untapping." The mark is read in the untap step of whoever controls the permanent then,
/// and this step clears it on each of them, tapped or not, so a permanent that was untapped
/// already untaps normally the step after. The untap is not replaced, it does not happen, so
/// a stun counter on a marked permanent stays. Called only in a game with
/// [`Capability::SkipsUntap`].
///
/// [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
fn skip_marked_untaps<L: Layout>(s: &mut State<L>) -> Bitboard<L::Slot> {
    let marked = s.marked(ObjectMarks::SKIPS_NEXT_UNTAP);
    if marked.is_empty() {
        return Bitboard::EMPTY;
    }
    let active = s.turn().active();
    let mut skipped = Bitboard::EMPTY;
    let mut i = 0;
    while i < s.battlefield().len() {
        let slot = s.battlefield()[i];
        if marked.contains(slot) && s.controller(slot) == active && s.permanent_at(slot).is_some() {
            s.unmark(slot, ObjectMarks::SKIPS_NEXT_UNTAP);
            if s.object(slot).is_tapped() {
                skipped.insert(slot);
            }
        }
        i += 1;
    }
    skipped
}

/// [`untap`], inside the group it opens. With `RESTRICTED`, the permanents in `skipped` stay
/// tapped, and with `stays_tapped` so do those whose own rule says they don't untap.
#[inline]
fn untap_all<L: Layout, const RESTRICTED: bool>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    skipped: Bitboard<L::Slot>,
    stays_tapped: bool,
) -> Result<(), Full> {
    let active = s.turn().active();
    let mut i = 0;
    while i < s.battlefield().len() {
        let slot = s.battlefield()[i];
        if s.controller(slot) == active
            && let Some(permanent) = s.permanent_at(slot)
            && (!RESTRICTED
                || !(skipped.contains(slot)
                    || stays_tapped && rule_change::static_untap_lock(s, t, slot)))
        {
            event::untap(s, t, sink, permanent)?;
        }
        i += 1;
    }
    Ok(())
}
