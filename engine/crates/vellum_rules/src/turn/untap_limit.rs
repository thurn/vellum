//! The untap step's limits on how many permanents a player untaps, as "Players can't untap more
//! than one nonbasic land during their untap steps." says ([`RuleKind::UntapLimit`], see
//! [CR 502.3]): "the active player determines which permanents they control will untap." and
//! "effects can keep one or more of a player’s permanents from untapping." The player picks as
//! many as the limit allows ([`Pending::LimitUntap`]) and the others stay tapped. Untapping
//! fewer is no option, because the choice is only which ones the limit keeps tapped.
//!
//! Each limit is asked about in turn, of the permanents that the answers so far let untap, so
//! two of one card allow no more and no fewer than one does. No player receives priority while
//! it is asked (see CR 502.4).
//!
//! Implements: none. Asks the choice of CR 502.3, which the `untap` module declares.
//!
//! [CR 502.3]: https://yawgatog.com/resources/magic-rules/#R5023

use vellum_card::Governed;
use vellum_kernel::rule_changes::RuleKind;

use super::untap_choice;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose};
use crate::continuous::rule_change;
use crate::decision::{Answers, Candidates, Decision, DecisionKind, OPTIONS, Opt};
use crate::filter::{self, Evaluate as _};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::Sink;
use crate::scratch::Scratch;
use crate::state::{Pending, State};
use crate::table::GameTable;

/// The permanents that would untap and that one limit is about, more than it allows, and the
/// number it allows.
struct Over<L: Layout> {
    permanents: Bitboard<L::Slot>,
    limit: u8,
}

/// The permanents that stay tapped once every limit is settled, `kept` among them, or `None` if
/// it opened a question. A player with no more permanents than a limit allows, or whose
/// permanents are all alike, is asked nothing. With no limit in the game, one empty-set test.
#[inline]
pub(super) fn settle<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    kept: Bitboard<L::Slot>,
) -> Result<Option<Bitboard<L::Slot>>, Full> {
    if t.rules_of(RuleKind::UntapLimit).is_empty() {
        return Ok(Some(kept));
    }
    settle_limits(s, t, sink, kept, Bitboard::EMPTY)
}

/// [`settle`] in a game with a limit, with `picked` the permanents chosen so far to untap under
/// the first limit that is still exceeded.
#[cold]
#[inline(never)]
fn settle_limits<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    mut kept: Bitboard<L::Slot>,
    mut picked: Bitboard<L::Slot>,
) -> Result<Option<Bitboard<L::Slot>>, Full> {
    while let Some(over) = exceeded(s, t, kept) {
        if s.has_stacks() && part_stacks(s, sink, &over, &mut kept)? {
            continue;
        }
        // Alike permanents need no question: any of them untap.
        while picked.count() < u32::from(over.limit) {
            let left = over.permanents & !picked;
            let offered = crate::engine::collapse(s, left);
            if offered.count() > 1 {
                s.ask(Pending::LimitUntap { kept, picked });
                return Ok(None);
            }
            picked |= offered;
        }
        kept |= over.permanents & !picked;
        picked = Bitboard::EMPTY;
    }
    Ok(Some(kept))
}

/// The first limit in battlefield order on more of the active player's permanents than it
/// allows, of those that would untap and are not in `kept`.
fn exceeded<L: Layout>(s: &State<L>, t: &GameTable, kept: Bitboard<L::Slot>) -> Option<Over<L>> {
    let active = s.turn().active();
    let untapping = untap_choice::untapping(s, t) & !kept;
    rule_change::makers(s, t, RuleKind::UntapLimit).find_map(|(maker, id, you)| {
        let rule = t.rule(id);
        let Governed::UntapAtMost { permanents, limit } = rule.what else {
            unreachable!("a rule change of the kind that limits untapping");
        };
        if !filter::is_for(&rule.players, active, you) {
            return None;
        }
        let words = s.words_of(maker);
        let permanents = untapping.filter(|slot| permanents.matches(s, t, slot, you, &words));
        (s.count_objects(permanents) > u64::from(limit)).then_some(Over { permanents, limit })
    })
}

/// Splits each stack of identical tokens in `over` into single tokens, at most as many as the
/// limit, and keeps the rest of the stack tapped: they are alike, so no choice needs more. Then
/// each permanent of a limit is one object. Returns whether there was a stack.
fn part_stacks<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    over: &Over<L>,
    kept: &mut Bitboard<L::Slot>,
) -> Result<bool, Full> {
    let stacks = over.permanents.filter(|slot| s.multiplicity(slot) > 1);
    let mut left = stacks;
    while let Some(slot) = left.min(|slot| slot) {
        left.remove(slot);
        for _ in 0..over.limit {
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

/// The question of [`Pending::LimitUntap`]: the active player picks one more permanent to untap.
/// The prompt's most is the limit, those picked so far among them, and there is no end to pick.
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    kept: Bitboard<L::Slot>,
    picked: Bitboard<L::Slot>,
) -> Result<Decision<L>, Full> {
    let over = exceeded(s, t, kept).expect("a limit that is exceeded");
    let left = crate::engine::collapse(s, over.permanents & !picked);
    let mut list: L::Queue<Opt<L>, OPTIONS> = Default::default();
    Candidates::<L>::extend_options(&mut list, left, |out, slot| out.push(Opt::Object(slot)))?;
    Ok(Decision::options(
        s.turn().active(),
        DecisionKind::ChooseUpTo,
        list,
        Prompt::new(Purpose::Untap).most(u16::from(over.limit)),
    ))
}

/// Answers [`Pending::LimitUntap`] with `slot`, which untaps. The question is asked again while
/// a limit leaves something to choose, and then the untap step goes on.
pub(crate) fn answer<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    x: &mut Scratch<L>,
    a: &mut dyn Answers<L>,
    kept: Bitboard<L::Slot>,
    mut picked: Bitboard<L::Slot>,
    slot: L::Slot,
) -> Result<(), Full> {
    picked.insert(slot);
    if let Some(kept) = settle_limits(s, t, &mut x.events, kept, picked)? {
        untap_choice::finish(s, t, x, a, kept)?;
    }
    Ok(())
}
