//! The untap step's question (see [CR 502.3]): "the active player determines which permanents
//! they control will untap. Then they untap them all simultaneously." A permanent whose own
//! ability says "You may choose not to untap this artifact during your untap step."
//! ([`RuleKind::MayStayTapped`]) is the one such choice a card gives, and the active player
//! makes it for every such permanent before any of their permanents untaps
//! ([`Pending::KeepTapped`]). A limit on how many permanents a player untaps is asked about after
//! it ([`super::untap_limit`]). No player receives priority while it is asked ([CR 502.4]):
//! "No player receives priority during the untap step".
//!
//! Implements: none. Asks the choice of CR 502.3, which the `untap` module declares.
//!
//! [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023
//! [CR 502.4]: https://yawgatog.com/resources/magic-rules/#R5024

use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose};
use crate::continuous::rule_change;
use crate::decision::{Answers, Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::scratch::Scratch;
use crate::state::{ObjectMarks, Pending, State};
use crate::table::{Capability, GameTable};
use crate::turn::paused_step;
use vellum_card::Types;
use vellum_kernel::rule_changes::RuleKind;

use super::untap_type;

/// Opens [`Pending::KeepTapped`] if the active player has a tapped permanent they may keep
/// tapped, of `types` if they chose which types untap ([`super::untap_type`]). Returns whether it
/// did, so the untap step waits for the answer. Called only in a game with a
/// [`RuleKind::MayStayTapped`] rule.
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(s: &mut State<L>, t: &GameTable, types: Types) -> bool {
    if candidates(s, t, types).is_empty() {
        return false;
    }
    s.ask(Pending::KeepTapped {
        kept: Bitboard::EMPTY,
        types,
    });
    true
}

/// The permanents the active player may keep tapped: those that would untap ([`untapping`]) and
/// have their own "You may choose not to untap" rule. One that lacks a type of `types`, those
/// chosen for this step, stays tapped anyway.
fn candidates<L: Layout>(s: &State<L>, t: &GameTable, types: Types) -> Bitboard<L::Slot> {
    (untapping(s, t) & !untap_type::kept(s, types))
        .filter(|slot| rule_change::own_rule_holds(s, t, slot, RuleKind::MayStayTapped))
}

/// The tapped permanents the active player controls that would untap in this untap step. One
/// that stays tapped anyway, by its own "doesn't untap" rule, an effect's lock, a "doesn't untap
/// during its controller's next untap step" mark, exert or "can't become untapped", is not among
/// them: there is nothing
/// to choose about it. One with a stun counter is, because its untapping is what the counter
/// replaces.
pub(super) fn untapping<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    let active = s.turn().active();
    let locks = t.rules_of(RuleKind::StaysTapped);
    let (skips, exerted) = if t.can(Capability::SkipsUntap) {
        let skips = s.marked(ObjectMarks::SKIPS_NEXT_UNTAP) | super::untap::kept_untaps(s);
        (skips, s.marked(ObjectMarks::EXERTED))
    } else {
        (Bitboard::EMPTY, Bitboard::EMPTY)
    };
    let mut untapping = Bitboard::EMPTY;
    for &slot in s.battlefield() {
        if s.controller(slot) != active
            || !s.object(slot).is_tapped()
            || s.permanent_at(slot).is_none()
        {
            continue;
        }
        let locked = !locks.is_empty()
            && (rule_change::static_untap_lock(s, t, slot)
                || rule_change::untap_lock_apart(s, t, slot));
        let skipped = skips.contains(slot)
            || exerted.contains(slot) && s.marks(slot).exerter() == Some(active);
        if !locked && !skipped && !rule_change::cant_untap(s, t, slot) {
            untapping.insert(slot);
        }
    }
    untapping
}

/// The question of [`Pending::KeepTapped`]: the active player picks one more permanent to
/// keep tapped, or ends, which untaps the rest. The end is the first option. The prompt's
/// most is every permanent they may keep, those kept so far among them.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kept: Bitboard<L::Slot>,
    types: Types,
) -> Result<Decision<L>, Full> {
    let all = candidates(s, t, types);
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    list.push(Opt::Done)?;
    let left = crate::engine::collapse(s, all & !kept);
    Candidates::<L>::extend_options(&mut list, left, |out, slot| out.push(Opt::Object(slot)))?;
    let most = u16::try_from(s.count_objects(all)).unwrap_or(u16::MAX);
    let prompt = Prompt::new(Purpose::KeepTapped).most(most);
    Ok(Decision::options(
        s.turn().active(),
        DecisionKind::ChooseUpTo,
        list,
        prompt,
    ))
}

/// Answers [`Pending::KeepTapped`]: a permanent picked is kept tapped, and the question is
/// asked again while another is left to pick. Once the player ends, or none is left, the
/// active player's permanents untap together but those kept, and the untap step ends
/// without priority (see CR 502.4). The untap step's locks are read as the permanents untap,
/// so a source kept tapped still keeps tapped what it locks.
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    (mut kept, types): (Bitboard<L::Slot>, Types),
    picked: Option<L::Slot>,
) -> Result<(), Full> {
    if let Some(slot) = picked {
        kept.insert(slot);
        if !(candidates(s, t, types) & !kept).is_empty() {
            s.ask(Pending::KeepTapped { kept, types });
            return Ok(());
        }
    }
    kept |= untap_type::kept(s, types);
    // A limit on untapping is asked about next, of the permanents not kept tapped here.
    if let Some(kept) = super::untap_limit::settle(s, t, &mut x.events, kept)? {
        finish(s, t, x, a, kept)?;
    }
    Ok(())
}

/// Untaps the active player's permanents together but those in `kept`, once the untap step's
/// questions are answered, and ends the step without priority (see CR 502.4).
pub(super) fn finish<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    kept: Bitboard<L::Slot>,
) -> Result<(), Full> {
    s.settle_question();
    super::untap::untap_permanents(s, t, &mut x.events, kept)?;
    if crate::replacement::may_ask::<L>(t) {
        paused_step::end_step(s, t, x, a)
    } else {
        super::end_step(s, t, &mut x.events)
    }
}
