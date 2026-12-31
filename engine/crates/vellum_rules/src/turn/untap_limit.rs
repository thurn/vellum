//! The untap step's limits on how many permanents a player untaps, as "Players can't untap more
//! than one nonbasic land during their untap steps." says ([`RuleKind::UntapLimit`], see
//! [CR 502.3]): "the active player determines which permanents they control will untap." and
//! "effects can keep one or more of a player’s permanents from untapping." The player picks as
//! many as the limits allow ([`Pending::LimitUntap`]) and the others stay tapped. Untapping
//! fewer is no option, because the choice is only which ones the limits keep tapped.
//!
//! Every limit applies at once: each pick is offered only the permanents that no limit is full
//! for, so two of one card allow no more and no fewer than one does, and a limit on nonbasic
//! lands beside one on all permanents never costs the player a pick. The limits are those of
//! permanents and of emblems. No player receives priority while it is asked (see CR 502.4).
//!
//! Implements: none. Asks the choice of CR 502.3, which the `untap` module declares.
//!
//! [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023

use vellum_card::{Governed, Words};
use vellum_kernel::rule_changes::RuleKind;

use super::untap_choice;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose};
use crate::continuous::rule_change;
use crate::decision::{Answers, Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::scratch::Scratch;
use crate::state::{Pending, State};
use crate::table::GameTable;

/// The permanents that stay tapped once every limit is settled, `kept` among them, or `None` if
/// it opened a question. A player with no more permanents than a limit allows, or whose
/// permanents are all alike, is asked nothing. With no limit in the game, one empty-set test.
#[inline]
pub(super) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    kept: Bitboard<L::Slot>,
) -> Result<Option<Bitboard<L::Slot>>, Full> {
    if t.rules_of(RuleKind::UntapLimit).is_empty() {
        return Ok(Some(kept));
    }
    settle_limits(s, t, sink, player, kept, Bitboard::EMPTY)
}

/// [`settle`] in a game with a limit, with `picked` the permanents chosen so far to untap.
#[cold]
#[inline(never)]
fn settle_limits<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    mut kept: Bitboard<L::Slot>,
    mut picked: Bitboard<L::Slot>,
) -> Result<Option<Bitboard<L::Slot>>, Full> {
    loop {
        let room = room(s, t, player, kept, picked);
        if room.over.is_empty() {
            return Ok(Some(kept));
        }
        if s.has_stacks() && part_stacks(s, sink, &room, &mut kept)? {
            continue;
        }
        let open = room.over & !picked & !room.full;
        if open.is_empty() {
            return Ok(Some(kept | (room.over & !picked)));
        }
        // A permanent that fewer would untap without is in every choice: it untaps unasked.
        let most = s
            .each_token(fill(s, t, player, kept, picked, Bitboard::EMPTY))
            .count();
        let forced = open.filter(|slot| {
            let mut without = Bitboard::EMPTY;
            without.insert(slot);
            s.each_token(fill(s, t, player, kept, picked, without))
                .count()
                < most
        });
        if !forced.is_empty() {
            picked |= forced;
            continue;
        }
        // Alike permanents need no question: any of them untaps.
        let offered = crate::engine::collapse(s, open);
        if offered.one_per_stack().count() > 1 {
            s.ask(Pending::LimitUntap {
                kept,
                picked,
                teammate: untap_choice::named(s, player),
            });
            return Ok(None);
        }
        picked |= offered;
    }
}

/// What the limits on the active player leave room for.
struct Room<L: Layout> {
    /// The permanents a limit is about that more would untap under than it allows.
    over: Bitboard<L::Slot>,
    /// Those of a limit that the picks so far have filled.
    full: Bitboard<L::Slot>,
    /// The most any of those limits allows.
    most: u8,
}

/// Calls `visit` with the permanents that each limit on `player`, an active player, is about, of those
/// that would untap and are not in `kept`, and the number it allows.
fn each_limit<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    kept: Bitboard<L::Slot>,
    visit: &mut dyn FnMut(Bitboard<L::Slot>, u8),
) {
    let untapping = untap_choice::untapping(s, t, player) & !kept;
    rule_change::each_maker(s, t, RuleKind::UntapLimit, &mut |maker, id, you| {
        let rule = t.rule(id);
        let Governed::UntapAtMost { permanents, limit } = rule.what else {
            unreachable!("a rule change of the kind that limits untapping");
        };
        if !s.is_for(&rule.players, player, you) {
            return;
        }
        let words = maker.map_or(Words::NONE, |maker| s.words_of(maker));
        let about = untapping.filter(|slot| permanents.matches(s, t, slot, you, &words));
        visit(about, limit);
    });
}

/// The [`Room`] left once `picked` untap.
fn room<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    kept: Bitboard<L::Slot>,
    picked: Bitboard<L::Slot>,
) -> Room<L> {
    let mut room: Room<L> = Room {
        over: Bitboard::EMPTY,
        full: Bitboard::EMPTY,
        most: 0,
    };
    each_limit(s, t, player, kept, &mut |about, limit| {
        if s.each_token(about).count() > u64::from(limit) {
            room.over |= about;
            room.most = room.most.max(limit);
            if s.each_token(about & picked).count() >= u64::from(limit) {
                room.full |= about;
            }
        }
    });
    room
}

/// `picked` and then each other permanent, none of `without`, that the limits have room for, in
/// battlefield order. Limits of which each two are apart or one within the other, as those of
/// one card or one on every permanent beside one on some, let this many untap however the
/// permanents are chosen.
fn fill<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    kept: Bitboard<L::Slot>,
    mut picked: Bitboard<L::Slot>,
    without: Bitboard<L::Slot>,
) -> Bitboard<L::Slot> {
    loop {
        let room = room(s, t, player, kept, picked);
        let open = room.over & !picked & !room.full & !without;
        let Some(slot) = open.min(|slot| slot) else {
            return picked;
        };
        picked.insert(slot);
    }
}

/// Whether any `picks` of `open` may untap beside `picked`. Where they may not, as two nonbasic
/// lands under a limit on those of one, the player is asked for one permanent at a time.
fn any_of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    kept: Bitboard<L::Slot>,
    picked: Bitboard<L::Slot>,
    open: Bitboard<L::Slot>,
    picks: u64,
) -> bool {
    let mut any = true;
    each_limit(s, t, player, kept, &mut |about, limit| {
        let room = u64::from(limit).saturating_sub(s.each_token(about & picked).count());
        any &= s.each_token(about & open).count().min(picks) <= room;
    });
    any
}

/// Splits each stack of identical tokens that a limit is about into single tokens, at most as
/// many as any limit allows, and keeps the rest of the stack tapped: they are alike, so no choice needs more. Then
/// each permanent of a limit is one object. Returns whether there was a stack.
fn part_stacks<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    room: &Room<L>,
    kept: &mut Bitboard<L::Slot>,
) -> Result<bool, Full> {
    let stacks = room.over.filter(|slot| s.multiplicity(slot) > 1);
    let mut left = stacks;
    while let Some(slot) = left.min(|slot| slot) {
        left.remove(slot);
        for _ in 0..room.most {
            if s.multiplicity(slot) > 1 {
                s.split_token_stack(sink, slot, 1)?;
            }
        }
        if s.multiplicity(slot) > 1 {
            kept.insert(slot);
        }
    }
    Ok(!stacks.is_empty())
}

/// The question of [`Pending::LimitUntap`]: the player asked picks a permanent to untap. The
/// prompt's most is how many more the player may choose together: all that are left to pick, or
/// one while some such choice would break a limit. There is no end to pick.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kept: Bitboard<L::Slot>,
    picked: Bitboard<L::Slot>,
    teammate: Option<Seat>,
) -> Result<Decision<L>, Full> {
    let player = untap_choice::asked(s, teammate);
    let now = room(s, t, player, kept, picked);
    let open = now.over & !picked & !now.full;
    let left = crate::engine::collapse(s, open);
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    Candidates::<L>::extend_options(&mut list, left, |out, slot| out.push(Opt::Object(slot)))?;
    let picks = s
        .each_token(fill(s, t, player, kept, picked, Bitboard::EMPTY))
        .count()
        - s.each_token(picked).count();
    let picks = if any_of(s, t, player, kept, picked, open, picks) {
        u16::try_from(picks).unwrap_or(u16::MAX)
    } else {
        1
    };
    Ok(Decision::options(
        player,
        DecisionKind::ChooseUpTo,
        list,
        Prompt::new(Purpose::Untap).most(picks),
    ))
}

/// Answers [`Pending::LimitUntap`] with `slot`, which untaps. The question is asked again while
/// the limits leave something to choose, and then the untap step goes on.
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    (kept, mut picked, teammate): (Bitboard<L::Slot>, Bitboard<L::Slot>, Option<Seat>),
    slot: L::Slot,
) -> Result<(), Full> {
    picked.insert(slot);
    let player = untap_choice::asked(s, teammate);
    if let Some(kept) = settle_limits(s, t, &mut x.events, player, kept, picked)? {
        untap_choice::go_on(s, t, x, a, player, kept)?;
    }
    Ok(())
}
