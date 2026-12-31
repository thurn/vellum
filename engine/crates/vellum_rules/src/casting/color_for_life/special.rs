//! The payments of mana outside the stack that ask how many symbols of a color to pay with life
//! ([`Pending::ColorForLife`]): turning a permanent face up, unlocking a door, plotting the
//! top card of a library, attacking, blocking and the price of a mana ability activated at priority. The life is paid at once, and then the rest of
//! the cost as it would be with no such rule. The companion special action costs {3}, which has
//! no symbol of a color.
//!
//! Implements: none. Asks for `casting::color_for_life`, its parent module.

use std::ops::AddAssign;

use vellum_card::CostPart;
use vellum_card::mana::SymbolCount;
use vellum_kernel::UnsignedNumber;

use super::{numbers, pay_life, pays_none, phyrexian_of, prompt, unanswerable};
use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaCost};
use crate::combat::{attack_cost, shared_attack};
use crate::continuous::combat_rules::phyrexian::phyrexian_attack_possible;
use crate::continuous::rule_change::as_paid;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::{Game, life, plot_top};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::{self, Paying};
use crate::objects::{face_down, room};
use crate::replacement::event::Sink;
use crate::state::{ColorForLife, Pending, State};
use crate::table::GameTable;

/// How many symbols of which color were paid with life: `None` where no rule lets any be.
#[derive(Clone, Copy)]
pub(crate) struct Paid(Option<(ManaColor, u8)>);

impl Paid {
    /// What is left of `cost`.
    pub(crate) fn left_of<N, S>(self, cost: ManaCost<N, S>) -> ManaCost<N, S>
    where
        N: From<u8> + AddAssign,
        S: SymbolCount,
    {
        match self.0 {
            Some((color, n)) => cost.paying_life_of(color, n),
            None => cost,
        }
    }
}

/// Asks how many symbols of what `paying` costs its player pays with life, under a rule or as
/// Phyrexian symbols of a cost to attack, or, where only mana can pay, returns that none are, so that the caller goes on to pay the cost. `None` once it is asked:
/// [`perform`] goes on then.
#[inline]
pub(crate) fn before<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    paying: ColorForLife<L>,
) -> Result<Option<Paid>, Full> {
    if super::possible(t)
        || (matches!(paying, ColorForLife::Attacking { .. }) && phyrexian_attack_possible(t))
    {
        ask(s, t, paying)
    } else {
        Ok(Some(Paid(None)))
    }
}

#[cold]
#[inline(never)]
fn ask<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    paying: ColorForLife<L>,
) -> Result<Option<Paid>, Full> {
    let player = payer(s, t, &paying);
    let Some(color) = color(s, t, player, &paying)? else {
        return Ok(Some(Paid(None)));
    };
    let (numbers, _) = choices(s, t, player, color, paying)?;
    if pays_none::<L>(&numbers) {
        return Ok(Some(Paid(Some((color, 0)))));
    }
    s.ask(Pending::ColorForLife(paying));
    Ok(None)
}

/// The player who makes the payment.
pub(crate) fn payer<L: Layout>(s: &State<L>, t: &GameTable, paying: &ColorForLife<L>) -> Seat {
    match *paying {
        ColorForLife::FacingUp { slot, .. } => s.controller(slot),
        ColorForLife::Price { slot, .. } => mana::payer(s, t, slot),
        ColorForLife::Unlocking { player, .. }
        | ColorForLife::Plotting { player, .. }
        | ColorForLife::Blocking { player, .. } => player,
        ColorForLife::Attacking { done, .. } => shared_attack::after(s, done.0),
    }
}

/// The color whose symbols `player` may pay with life in `paying`: that of a rule in force, or of
/// the Phyrexian symbols of a cost to attack, where no rule's color is among what it owes. A rule
/// that keeps life from being paid for a mana ability ([`life::pays_for_mana`]) keeps it from its
/// price too.
fn color<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: &ColorForLife<L>,
) -> Result<Option<ManaColor>, Full> {
    let rule = super::color(s, t, player).filter(|_| {
        !matches!(paying, ColorForLife::Price { .. }) || life::pays_for_mana(s, t, player)
    });
    if let ColorForLife::Attacking { cost, .. } = paying
        && phyrexian_attack_possible(t)
        && rule.is_none_or(|color| cost.symbols_of(color) == 0)
        && let Some((color, _)) = phyrexian_of(&attack_cost::phyrexian_owed(s, t, player)?)
    {
        return Ok(Some(color));
    }
    Ok(rule)
}

/// The most symbols of `color` that `player` may pay with life to attack: any number under a
/// rule, else those that are Phyrexian.
fn most_attacking<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    color: ManaColor,
) -> Result<u64, Full> {
    if super::color(s, t, player) == Some(color) {
        return Ok(u64::MAX);
    }
    let phyrexian = attack_cost::phyrexian_owed(s, t, player)?;
    Ok(phyrexian_of(&phyrexian).map_or(0, |(_, n)| n))
}

/// The numbers of symbols that `player` may pay with life, and the cost as a prompt shows it.
fn choices<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    color: ManaColor,
    paying: ColorForLife<L>,
) -> Result<(L::Queue<Opt<L>, OPTIONS>, ManaCost), Full> {
    let none = Bitboard::EMPTY;
    Ok(match paying {
        ColorForLife::FacingUp { slot, cost } => {
            let beside = life_beside(&cost);
            let mana = cost.mana.with_x(0);
            let found = numbers(
                s,
                t,
                player,
                (color, mana),
                beside.into(),
                &mut |_, left, life| {
                    let paying = face_down::turning_up(s, t, slot, &cost)?
                        .owing(beside.saturating_add(life))
                        .with_x(cost.mana.x > 0);
                    mana::payable_without_outlets(
                        s,
                        t,
                        player,
                        as_paid(s, t, player, left)?,
                        none,
                        paying,
                    )
                },
            )?;
            (found, mana)
        }
        ColorForLife::Unlocking { cost, .. } => {
            let found = numbers(s, t, player, (color, cost), 0, &mut |_, left, life| {
                room::payable(s, t, player, left, life)
            })?;
            (found, cost)
        }
        ColorForLife::Plotting { cost, .. } => {
            let found = numbers(s, t, player, (color, cost), 0, &mut |_, left, life| {
                plot_top::payable(s, t, player, left, life)
            })?;
            (found, cost)
        }
        ColorForLife::Attacking { cost, .. } | ColorForLife::Blocking { cost, .. } => {
            let most = if matches!(paying, ColorForLife::Attacking { .. }) {
                most_attacking(s, t, player, color)?
            } else {
                u64::MAX
            };
            let found = numbers(s, t, player, (color, cost), 0, &mut |n, left, life| {
                if u64::from(n) > most {
                    return Ok(false);
                }
                let paying = Paying::NOTHING.owing(life);
                mana::payable_without_outlets(
                    s,
                    t,
                    player,
                    as_paid(s, t, player, left)?,
                    none,
                    paying,
                )
            })?;
            (found, cost.map_generic(UnsignedNumber::to_u8_saturating))
        }
        ColorForLife::Price {
            slot,
            ability,
            cost,
            ..
        } => {
            let (paying, kept) = mana::price_terms(s, t, player, slot, ability);
            let beside = paying.owes();
            let found = numbers(
                s,
                t,
                player,
                (color, cost),
                beside.into(),
                &mut |_, left, life| {
                    let paying = paying.owing(beside.saturating_add(life));
                    for left in mana::prices_as_paid(s, t, player, slot, ability, left) {
                        if mana::payable_without_outlets(s, t, player, left, kept, paying)? {
                            return Ok(true);
                        }
                    }
                    Ok(false)
                },
            )?;
            (found, cost)
        }
    })
}

/// The life that the parts of `cost`, one to turn a permanent face up, take beside its mana.
pub(crate) fn life_beside(cost: &vellum_card::Cost) -> u16 {
    (cost.parts().iter())
        .map(|part| {
            if let CostPart::Life(n) = *part {
                u16::from(n)
            } else {
                0
            }
        })
        .fold(0, u16::saturating_add)
}

/// The least life that `player` must pay for symbols of a color to make the payment `paying` with
/// the mana they have now: 0 where no rule lets them pay any.
pub(crate) fn least_life<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    paying: ColorForLife<L>,
) -> Result<u8, Full> {
    use crate::layout::Queue as _;
    let Some(color) = color(s, t, player, &paying)? else {
        return Ok(0);
    };
    let (numbers, _) = choices(s, t, player, color, paying)?;
    Ok(match numbers.as_slice().first() {
        Some(&Opt::Number(n)) => n.to_u8_saturating().saturating_mul(2),
        _ => 0,
    })
}

/// The question of [`Pending::ColorForLife`]. It has no answer once the player can no longer pay,
/// as when a permanent they could have tapped left with its owner.
#[cold]
#[inline(never)]
pub(crate) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    paying: ColorForLife<L>,
) -> Result<Decision<L>, Full> {
    let player = payer(s, t, &paying);
    let Some(color) = color(s, t, player, &paying)? else {
        return Ok(unanswerable(player));
    };
    let (numbers, cost) = choices(s, t, player, color, paying)?;
    let prompt = prompt(color, cost);
    Ok(Decision::options(
        player,
        DecisionKind::Mode,
        numbers,
        prompt,
    ))
}

/// Applies the answer `option` to [`Pending::ColorForLife`]: pays the life, and goes on to the rest
/// of the cost.
#[cold]
#[inline(never)]
pub(crate) fn perform<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    paying: ColorForLife<L>,
    option: Opt<L>,
) -> Result<(), Full> {
    let Opt::Number(n) = option else {
        unreachable!("a number of symbols to pay with life");
    };
    let n = n.to_u8_saturating();
    let player = payer(s, t, &paying);
    let color = color(s, t, player, &paying)?.expect("what asked");
    let paid = Paid(Some((color, n)));
    s.settle_question();
    pay_life(&mut Game::new(s, t, sink), player, n)?;
    match paying {
        ColorForLife::FacingUp { slot, cost } => {
            let permanent = s.permanent_at(slot).expect("the permanent asked about");
            let left = paid.left_of(cost.mana.with_x(0));
            face_down::pay_rest(s, t, sink, permanent, cost, left)
        }
        ColorForLife::Unlocking {
            player,
            slot,
            door,
            cost,
        } => room::pay_rest(s, t, sink, player, slot, door, paid.left_of(cost)),
        ColorForLife::Plotting { player, slot, cost } => {
            plot_top::pay_rest(s, t, sink, player, slot, paid.left_of(cost))
        }
        ColorForLife::Blocking { player, cost, done } => {
            crate::combat::block_cost::pay_rest(s, t, sink, player, done, paid.left_of(cost))
        }
        ColorForLife::Attacking { cost, done } => {
            attack_cost::pay_rest(s, t, sink, paid.left_of(cost), done.0)
        }
        ColorForLife::Price {
            slot,
            ability,
            cost,
            x,
        } => mana::pay_price(s, t, sink, slot, ability, paid.left_of(cost), x),
    }
}
