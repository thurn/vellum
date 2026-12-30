//! Paying to end a continuous effect that a spell or ability started, as "You may pay {W} to end this
//! effect." says ([`vellum_card::KeywordEffect::MayPayToEnd`]).
//!
//! See CR 116.2c: "Some effects allow a player to take an action at a later time, usually to end a
//! continuous effect or to stop a delayed triggered ability from triggering." The effect lies on a
//! permanent with a mark beside it that names the player who may pay
//! ([`State::let_latest_be_ended`]), the one who controlled the spell or ability. They may pay
//! whenever they have priority, whoever controls the permanent by then. Nothing goes on the stack,
//! and what stops abilities from being activated doesn't stop it. Once they have paid, the effect
//! is gone, and state-based actions see the permanent as it is without it.
//!
//! Implements: none. The module of stopping a delayed ability declares the rule.

use vellum_card::{Governed, ManaCost};

use super::cancel_delayed;
use crate::decision::{OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue, index};
use crate::mana as payment;
use crate::replacement::event::Sink;
use crate::state::{ContinuousEffect, Pending, RuleKind, State};
use crate::table::GameTable;

/// What `player` may pay to end the effect that `mark` is beside, if `mark` is one and theirs.
fn cost<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    mark: &ContinuousEffect<L>,
) -> Option<ManaCost> {
    let (rule, by) = s.ended_for(t, mark)?;
    if let Governed::EndedFor(cost) = t.rule(rule).what
        && usize::try_from(by) == Ok(player.index())
    {
        Some(cost)
    } else {
        None
    }
}

/// Appends to `player`'s priority options each effect that they can pay to end. One test in a game
/// with no card that starts such an effect.
#[inline]
pub(crate) fn options<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    if t.rules_of(RuleKind::EndedFor).is_empty() {
        return Ok(());
    }
    offer(s, t, player, out)
}

#[cold]
#[inline(never)]
fn offer<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    out: &mut L::Queue<Opt<L>, OPTIONS>,
) -> Result<(), Full> {
    for (i, mark) in s.effects().iter().enumerate() {
        if let Some(cost) = cost(s, t, player, mark)
            && cancel_delayed::payable(s, t, player, cost)?
        {
            out.push(Opt::EndEffect(index::<L>(i)))?;
        }
    }
    Ok(())
}

/// Takes the special action: pays the cost by the one payment plan there is, or asks how, then ends
/// the effect whose mark is at `at`. The player then has priority again (see CR 116.3).
pub(crate) fn begin<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    at: L::Index,
) -> Result<(), Full> {
    s.give_priority(player);
    let mark = s.effects()[Into::<usize>::into(at)];
    let cost = cost(s, t, player, &mark).expect("the action is offered only to who may pay");
    let remaining = cancel_delayed::pay_at_once(s, t, sink, player, cost)?;
    go_on(s, player, &mark, remaining);
    Ok(())
}

/// Applies an answer to the question of paying to end the effect whose mark is at `at`, of which
/// `remaining` was still to pay, and ends the effect once the cost is paid.
pub(crate) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    (at, remaining): (L::Index, ManaCost),
    option: Opt<L>,
) -> Result<(), Full> {
    let mark = s.effects()[Into::<usize>::into(at)];
    let paying = payment::Paying::NOTHING;
    let remaining =
        crate::objects::face_down::pay_mana(s, t, sink, player, remaining, option, paying)?;
    go_on(s, player, &mark, remaining);
    Ok(())
}

/// Goes on once some mana was paid: asks for the `remaining` cost, or ends the effect. A permanent
/// sacrificed for the mana may have ended other effects, which moves the mark, so its place is looked
/// up again. If it is gone itself there is nothing left to end.
fn go_on<L: Layout>(
    s: &mut State<L>,
    player: Seat,
    mark: &ContinuousEffect<L>,
    remaining: ManaCost,
) {
    match place(s, mark) {
        Some(at) if !remaining.is_zero() => s.ask(Pending::EndEffectPayment {
            player,
            effect: index::<L>(at),
            remaining,
        }),
        at => {
            s.settle_question();
            if at.is_some() {
                s.end_marked(mark);
            }
            s.give_priority(player);
        }
    }
}

/// Where `mark` is among the effects now.
fn place<L: Layout>(s: &State<L>, mark: &ContinuousEffect<L>) -> Option<usize> {
    s.effects().iter().position(|e| e == mark)
}

/// The mark of the effect that the open question asks a player to pay for, if it asks that.
pub(super) fn being_ended<L: Layout>(s: &State<L>) -> Option<ContinuousEffect<L>> {
    let &Pending::EndEffectPayment { effect, .. } = s.pending() else {
        return None;
    };
    s.effects().get(Into::<usize>::into(effect)).copied()
}

/// Points the open payment at `mark` again after a player left the game with their own permanents,
/// and returns whether the effect still lasts.
pub(super) fn follow<L: Layout>(s: &mut State<L>, mark: &ContinuousEffect<L>) -> bool {
    let &Pending::EndEffectPayment {
        player, remaining, ..
    } = s.pending()
    else {
        return false;
    };
    let Some(at) = place(s, mark) else {
        return false;
    };
    s.ask(Pending::EndEffectPayment {
        player,
        effect: index::<L>(at),
        remaining,
    });
    true
}
