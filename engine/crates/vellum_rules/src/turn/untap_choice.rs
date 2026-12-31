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
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::scratch::Scratch;
use crate::state::{ObjectMarks, Pending, State};
use crate::table::{Capability, GameTable};
use crate::turn::paused_step;
use vellum_card::Types;
use vellum_kernel::rule_changes::RuleKind;

use super::untap_type;

/// Asks `player`, who is an active player, the untap step's questions, and then each active player
/// after them in seat order where teams share their turns, whose `kept` were settled before. Returns
/// the permanents that stay tapped once nobody is left to ask, or `None` if a question is open.
/// Then they all untap together (see CR 502.3).
#[inline]
pub(super) fn ask_from<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    kept: Bitboard<L::Slot>,
) -> Result<Option<Bitboard<L::Slot>>, Full> {
    if !t.rules_of(RuleKind::UntapsOneType).is_empty() && untap_type::ask(s, t, sink, player, kept)?
    {
        return Ok(None);
    }
    if !t.rules_of(RuleKind::MayStayTapped).is_empty() && ask(s, t, player, kept, Types::NONE) {
        return Ok(None);
    }
    match super::untap_limit::settle(s, t, sink, player, kept)? {
        Some(kept) => ask_teammates_after(s, t, sink, player, kept),
        None => Ok(None),
    }
}

/// [`ask_from`] the active player after `player`, whose own questions are answered.
#[inline]
pub(super) fn ask_teammates_after<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    kept: Bitboard<L::Slot>,
) -> Result<Option<Bitboard<L::Slot>>, Full> {
    if s.shares_turns() {
        ask_next_teammate(s, t, sink, player, kept)
    } else {
        Ok(Some(kept))
    }
}

/// [`ask_teammates_after`] where teams share their turns.
#[cold]
#[inline(never)]
fn ask_next_teammate<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    kept: Bitboard<L::Slot>,
) -> Result<Option<Bitboard<L::Slot>>, Full> {
    let next = (s.active_players().in_seat_order()).find(|seat| seat.index() > player.index());
    match next {
        Some(next) => ask_from(s, t, sink, next, kept),
        None => Ok(Some(kept)),
    }
}

/// How the untap step's questions name `player`, who is asked ([`Pending::KeepTapped`]).
pub(super) fn named<L: Layout>(s: &State<L>, player: Seat) -> Option<Seat> {
    (player != s.turn().active()).then_some(player)
}

/// The player that a question of the untap step names by `teammate` ([`named`]).
pub(super) fn asked<L: Layout>(s: &State<L>, teammate: Option<Seat>) -> Seat {
    teammate.unwrap_or(s.turn().active())
}

/// Opens [`Pending::KeepTapped`] if `player`, an active player, has a tapped permanent they may keep
/// tapped, of `types` if they chose which types untap ([`super::untap_type`]). Returns whether it
/// did, so the untap step waits for the answer. Called only in a game with a
/// [`RuleKind::MayStayTapped`] rule.
#[cold]
#[inline(never)]
pub(super) fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    player: Seat,
    kept: Bitboard<L::Slot>,
    types: Types,
) -> bool {
    if candidates(s, t, player, types).is_empty() {
        return false;
    }
    s.ask(Pending::KeepTapped {
        kept,
        types,
        teammate: named(s, player),
    });
    true
}

/// The permanents that `player`, an active player, may keep tapped: those that would untap ([`untapping`]) and
/// have their own "You may choose not to untap" rule. One that lacks a type of `types`, those
/// chosen for this step, stays tapped anyway.
fn candidates<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    types: Types,
) -> Bitboard<L::Slot> {
    (untapping(s, t, player) & !untap_type::kept(s, player, types))
        .filter(|slot| rule_change::own_rule_holds(s, t, slot, RuleKind::MayStayTapped))
}

/// The tapped permanents that `player`, an active player, controls that would untap in this untap step. One
/// that stays tapped anyway, by its own "doesn't untap" rule, an effect's lock, a "doesn't untap
/// during its controller's next untap step" mark, exert or "can't become untapped", is not among
/// them: there is nothing
/// to choose about it. One with a stun counter is, because its untapping is what the counter
/// replaces.
pub(super) fn untapping<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Bitboard<L::Slot> {
    let locks = t.rules_of(RuleKind::StaysTapped);
    let (skips, exerted) = if t.can(Capability::SkipsUntap) {
        let skips = s.marked(ObjectMarks::SKIPS_NEXT_UNTAP) | super::untap::kept_untaps(s, player);
        (skips, s.marked(ObjectMarks::EXERTED))
    } else {
        (Bitboard::EMPTY, Bitboard::EMPTY)
    };
    let mut untapping = Bitboard::EMPTY;
    for &slot in s.battlefield() {
        if s.controller(slot) != player
            || !s.object(slot).is_tapped()
            || s.permanent_at(slot).is_none()
        {
            continue;
        }
        let locked = !locks.is_empty()
            && (rule_change::static_untap_lock(s, t, slot)
                || rule_change::untap_lock_apart(s, t, slot));
        let skipped = skips.contains(slot)
            || exerted.contains(slot) && s.marks(slot).exerter().is_some_and(|by| s.is_active(by));
        if !locked && !skipped && !rule_change::cant_untap(s, t, slot) {
            untapping.insert(slot);
        }
    }
    untapping
}

/// The question of [`Pending::KeepTapped`]: the player asked picks one more permanent to
/// keep tapped, or ends, which untaps the rest. The end is the first option. The prompt's
/// most is every permanent they may keep, those kept so far among them.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kept: Bitboard<L::Slot>,
    types: Types,
    teammate: Option<Seat>,
) -> Result<Decision<L>, Full> {
    let player = asked(s, teammate);
    let all = candidates(s, t, player, types);
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    list.push(Opt::Done)?;
    let left = crate::engine::collapse(s, all & !kept);
    Candidates::<L>::extend_options(&mut list, left, |out, slot| out.push(Opt::Object(slot)))?;
    let most = u16::try_from(s.each_token(all).count()).unwrap_or(u16::MAX);
    let prompt = Prompt::new(Purpose::KeepTapped).most(most);
    Ok(Decision::options(
        player,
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
    (mut kept, types, teammate): (Bitboard<L::Slot>, Types, Option<Seat>),
    picked: Option<L::Slot>,
) -> Result<(), Full> {
    let player = asked(s, teammate);
    if let Some(slot) = picked {
        kept.insert(slot);
        if !(candidates(s, t, player, types) & !kept).is_empty() {
            s.ask(Pending::KeepTapped {
                kept,
                types,
                teammate,
            });
            return Ok(());
        }
    }
    kept |= untap_type::kept(s, player, types);
    // A limit on untapping is asked about next, of the permanents not kept tapped here.
    if let Some(kept) = super::untap_limit::settle(s, t, &mut x.events, player, kept)? {
        go_on(s, t, x, a, player, kept)?;
    }
    Ok(())
}

/// Once the questions of `player` are answered, asks the active players after them, or else
/// finishes the step ([`finish`]).
pub(super) fn go_on<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    player: Seat,
    kept: Bitboard<L::Slot>,
) -> Result<(), Full> {
    if let Some(kept) = ask_teammates_after(s, t, &mut x.events, player, kept)? {
        finish(s, t, x, a, kept)?;
    }
    Ok(())
}

/// Untaps the active player's permanents together but those in `kept`, once the untap step's
/// questions are answered, and ends the step without priority (see CR 502.4).
fn finish<L: Layout>(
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
