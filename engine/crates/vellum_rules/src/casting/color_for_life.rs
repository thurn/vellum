//! A rule that lets a player pay life for the symbols of a color in the costs they pay, as "For
//! each {B} in a cost, you may pay 2 life rather than pay that mana." does
//! ([`Governed::LifeForMana`]).
//!
//! Implements: none. Pays symbols of a color as `casting::phyrexian` pays Phyrexian ones.
//!
//! See [CR 107.4f]: "A Phyrexian mana symbol represents a cost that can be paid either with one
//! mana of its color or by paying 2 life." The rule changes how a cost may be paid and not the
//! cost, so the player chooses how many symbols to pay with life once the total cost is
//! determined, and before they pay any of it:
//!
//! - a spell or an activated ability asks at [`CastStep::ColorForLife`], after its modes, targets
//!   and choices of costs, and [`Casting::life_for`] keeps the answer;
//! - a cost that a resolving effect asks for ([`super::payment`]) asks as it is paid ([`choose`]);
//! - turning a permanent face up, unlocking a door, plotting the top card of a library, attacking
//!   and the price of a mana ability ask with a question of their own ([`special`]).
//!
//! One question covers the plain, the Phyrexian and the hybrid symbols of the color. Phyrexian
//! symbols of another color are asked about before it, by [`super::phyrexian`]. Every check of
//! what a player can pay tries each number of symbols too ([`payable_so`]). A game none of whose
//! cards has such a rule reads one empty set.
//!
//! [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f

use std::ops::AddAssign;

use vellum_card::Governed;
use vellum_card::mana::SymbolCount;
use vellum_kernel::layout::PaymentCost;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use crate::bitboard::Bitboard;
use crate::card::{ManaColor, ManaCost, Prompt, Purpose, Stop};
use crate::continuous::rule_change::as_paid;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::interpret::choices;
use crate::layout::{Layout, Queue};
use crate::mana::{self, Paying};
use crate::resolution::Resolution;
use crate::state::{CastStep, Casting, Pending, RuleKind, State};
use crate::table::GameTable;

use super::costs::{Payability, symbols_of_x, total_cost};
use super::steps::top;

pub(crate) mod special;

/// Whether some card of the game has such a rule, or lets a caster pay life for fewer symbols of a
/// color ([`super::life_for_less`]): a cost keeps its symbols until both are chosen.
#[inline]
pub(crate) fn possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::LifeForMana).is_empty() || super::life_for_less::possible(t)
}

/// [`color`] for the cost of a spell or of an activated ability that isn't a mana ability, which a
/// rule may keep life from being paid for ([`life::pays_to_cast`]).
#[inline]
pub(super) fn color_to_cast<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
) -> Option<ManaColor> {
    color(s, t, player).filter(|_| life::pays_to_cast(s, t, player))
}

/// The color whose symbols a rule in force lets `player` pay with life. Two rules about one color
/// let them do nothing more than one does. No two cards name different colors: the first counts.
#[inline]
pub(crate) fn color<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<ManaColor> {
    if possible(t) {
        in_force(s, t, player)
    } else {
        None
    }
}

#[cold]
#[inline(never)]
fn in_force<L: Layout>(s: &State<L>, t: &GameTable, player: Seat) -> Option<ManaColor> {
    let rules = s
        .rules_for(player)
        .common(t.rules_of(RuleKind::LifeForMana));
    let id = rules.iter().next()?;
    let Governed::LifeForMana(color) = t.rule(id).what else {
        unreachable!("a rule of kind LifeForMana");
    };
    Some(color)
}

/// The most of `symbols` symbols that `player` has the life to pay for, 2 each, beside the
/// `beside` life the rest of the cost takes (see CR 119.4): "the player may do so only if their
/// life total is greater than or equal to the amount of the payment."
pub(in crate::casting) fn most<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    symbols: u64,
    beside: u64,
) -> u8 {
    let symbols = u8::try_from(symbols).unwrap_or(u8::MAX);
    let symbols = symbols.min(Casting::<L>::MOST_LIFE_FOR);
    (1..=symbols)
        .rev()
        .find(|&n| {
            L::Life::try_from_u64(beside.saturating_add(2 * u64::from(n)))
                .is_some_and(|life| life::can_pay_total(s, t, player, life))
        })
        .unwrap_or(0)
}

/// Whether `player` can pay `cost`, as `pays` judges it, once some number of its symbols are paid
/// with life under a rule in force, none if that already pays it. `pays` is given the mana left
/// and the life paid for the rest, and `beside` is the life the cost takes besides.
#[inline]
pub(crate) fn payable_so<L: Layout, N, S>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<N, S>,
    beside: u64,
    mut pays: impl FnMut(ManaCost<N, S>, u16) -> Result<bool, Full>,
) -> Result<bool, Full>
where
    N: Copy + From<u8> + AddAssign,
    S: SymbolCount,
{
    if pays(cost, 0)? {
        return Ok(true);
    }
    if !possible(t) {
        return Ok(false);
    }
    payable_with_life(s, t, player, cost, beside, &mut pays)
}

/// The color and number of the Phyrexian symbols in `phyrexian`, a cost of those alone. A cost
/// to attack has them of one color.
pub(crate) fn phyrexian_of<N: Copy, S: SymbolCount>(
    phyrexian: &ManaCost<N, S>,
) -> Option<(ManaColor, u64)> {
    (ManaColor::ALL.into_iter())
        .map(|color| (color, phyrexian.symbols_of(color)))
        .find(|&(_, n)| n > 0)
}

/// [`payable_so`] for a cost some of whose symbols are Phyrexian, those in `phyrexian`, which
/// life may pay whether or not a rule says so
/// (see [CR 107.4f](https://yawgatog.com/resources/magic-rules/#R1074f)). `beside` is the life the
/// cost takes besides, which `pays` is not given.
pub(crate) fn payable_phyrexian<L: Layout, N, S>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<N, S>,
    phyrexian: ManaCost<N, S>,
    beside: u64,
    mut pays: impl FnMut(ManaCost<N, S>, u16) -> Result<bool, Full>,
) -> Result<bool, Full>
where
    N: Copy + From<u8> + AddAssign,
    S: SymbolCount,
{
    let Some((color, symbols)) = phyrexian_of(&phyrexian) else {
        return payable_so(s, t, player, cost, beside, pays);
    };
    for n in 0..=most(s, t, player, symbols, beside) {
        let paid = 2 * u16::from(n);
        let left = cost.paying_life_of(color, n);
        if payable_so(
            s,
            t,
            player,
            left,
            beside + u64::from(paid),
            |left, more| pays(left, paid.saturating_add(more)),
        )? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// [`payable_so`] for the cost of a spell or of an activated ability that isn't a mana ability
/// ([`color_to_cast`]).
#[inline]
pub(super) fn payable_to_cast<L: Layout, N, S>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<N, S>,
    beside: u64,
    mut pays: impl FnMut(ManaCost<N, S>, u16) -> Result<bool, Full>,
) -> Result<bool, Full>
where
    N: Copy + From<u8> + AddAssign,
    S: SymbolCount,
{
    if life::pays_to_cast(s, t, player) {
        payable_so(s, t, player, cost, beside, pays)
    } else {
        pays(cost, 0)
    }
}

#[cold]
#[inline(never)]
fn payable_with_life<L: Layout, N, S>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost<N, S>,
    beside: u64,
    pays: &mut dyn FnMut(ManaCost<N, S>, u16) -> Result<bool, Full>,
) -> Result<bool, Full>
where
    N: Copy + From<u8> + AddAssign,
    S: SymbolCount,
{
    let Some(color) = in_force(s, t, player) else {
        return Ok(false);
    };
    for n in 1..=most(s, t, player, cost.symbols_of(color), beside) {
        if pays(cost.paying_life_of(color, n), 2 * u16::from(n))? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// [`mana::payable`] for a cost paid as an effect resolves, some of whose symbols may be paid with
/// life.
#[inline]
pub(crate) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    cost: ManaCost,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<bool, Full> {
    let beside = paying.owes();
    payable_so(s, t, player, cost, beside.into(), |cost, life| {
        let paying = paying.owing(beside.saturating_add(life));
        mana::payable(s, t, player, as_paid(s, t, player, cost)?, exclude, paying)
    })
}

/// Each number of the symbols of `color` in `cost` that `player` may pay with life, from none up,
/// after which the rest is payable, as `pays` judges it ([`payable_so`]).
fn numbers<L: Layout, N, S>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    (color, cost): (ManaColor, ManaCost<N, S>),
    beside: u64,
    pays: &mut dyn FnMut(u8, ManaCost<N, S>, u16) -> Result<bool, Full>,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full>
where
    N: Copy + From<u8> + AddAssign,
    S: SymbolCount,
{
    let mut out: L::Queue<Opt<L>, OPTIONS> = Default::default();
    for n in 0..=most(s, t, player, cost.symbols_of(color), beside) {
        if pays(n, cost.paying_life_of(color, n), 2 * u16::from(n))? {
            out.push(Opt::Number(L::Count::from(n)))?;
        }
    }
    Ok(out)
}

/// Whether `numbers` has nothing to ask about and no life is paid. A cost asked about was payable as
/// it was offered, so some number pays it; were there none, mana pays. Where some other number is
/// the one answer, the question is asked and answered as every question with one answer is, so
/// that what follows the game sees how the cost was paid.
pub(super) fn pays_none<L: Layout>(numbers: &L::Queue<Opt<L>, OPTIONS>) -> bool {
    match numbers.as_slice() {
        [] => true,
        &[Opt::Number(n)] => n.is_zero(),
        _ => false,
    }
}

/// The question of how many symbols of `color` in `cost` to pay with life, asked as the one about
/// Phyrexian symbols is ([`Purpose::PhyrexianCost`]). Its count names the color, as one more than
/// its index, since `cost` holds the symbols as plain ones.
pub(super) fn prompt(color: ManaColor, cost: ManaCost) -> Prompt {
    let symbols = u16::try_from(cost.symbols_of(color)).unwrap_or(u16::MAX);
    let named = u16::try_from(color.index() + 1).expect("a color");
    (Prompt::new(Purpose::PhyrexianCost).cost(cost))
        .most(symbols)
        .count(named)
}

/// `cost`, the total cost of the spell that `c` casts, once the symbols that `c` chose to pay with
/// life are gone. While the choice is still to be made it keeps every symbol.
#[inline]
pub(super) fn left_of_spell<L: Layout>(c: &Casting<L>, cost: PaymentCost<L>) -> PaymentCost<L> {
    match c.life_for() {
        Some((color, n)) => cost.paying_life_of(color, n),
        None => cost,
    }
}

/// Whether `c` has still to choose how many symbols it pays with life, or how often to pay life for
/// fewer of them ([`super::life_for_less`]). Its total cost keeps every
/// symbol until then, even where mana of any type may pay for them ([`super::costs::with_any_mana`]).
#[inline]
pub(super) fn undecided<L: Layout>(s: &State<L>, t: &GameTable, c: &Casting<L>) -> bool {
    possible(t)
        && c.life_for().is_none()
        && (super::life_for_less::undecided(t, c) || color_to_cast(s, t, c.player).is_some())
}

/// Settles how many symbols of the total cost `c` pays with life, before any of it is paid, and
/// returns whether that is asked: a cost that mana alone can pay is not asked about.
#[inline]
pub(super) fn asks<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    c: &mut Casting<L>,
) -> Result<bool, Full> {
    if !possible(t) || c.life_for().is_some() {
        return Ok(false);
    }
    settle(s, t, c)
}

#[cold]
#[inline(never)]
fn settle<L: Layout>(s: &mut State<L>, t: &GameTable, c: &mut Casting<L>) -> Result<bool, Full> {
    let Some(color) = color_to_cast(s, t, c.player) else {
        return Ok(false);
    };
    let numbers = cast_numbers(s, t, c, color)?;
    if pays_none::<L>(&numbers) {
        *c = c.with_life_for(color, 0);
        return Ok(false);
    }
    c.step = CastStep::ColorForLife;
    s.ask(Pending::Casting(*c));
    Ok(true)
}

/// The numbers of symbols that `c` may pay with life ([`numbers`]).
fn cast_numbers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    color: ManaColor,
) -> Result<L::Queue<Opt<L>, OPTIONS>, Full> {
    let entry = top(s);
    // Life pays for no part of X.
    let cost = total_cost(s, t, entry, c)?;
    let cost = cost.paying_life_of(color, symbols_of_x(s, t, entry, c, color)?);
    let beside = super::owed::beside(s, t, entry, c);
    let payability = Payability::of(s, t, entry);
    numbers(s, t, c.player, (color, cost), beside, &mut |n, _, _| {
        let chosen = c.with_life_for(color, n);
        let cost = total_cost(s, t, entry, &chosen)?;
        payability.covers(s, t, &chosen, entry, cost)
    })
}

/// The question of [`CastStep::ColorForLife`].
#[cold]
#[inline(never)]
pub(super) fn decision<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
) -> Result<Decision<L>, Full> {
    let Some(color) = in_force(s, t, c.player) else {
        return Ok(unanswerable(c.player));
    };
    let cost = total_cost(s, t, top(s), c)?;
    let numbers = cast_numbers(s, t, c, color)?;
    let of_x = symbols_of_x(s, t, top(s), c, color)?;
    let symbols = cost.symbols_of(color).saturating_sub(of_x.into());
    let prompt = prompt(color, cost.prompt_cost()).most(symbols.try_into().unwrap_or(u16::MAX));
    Ok(Decision::options(
        c.player,
        DecisionKind::Mode,
        numbers,
        prompt,
    ))
}

/// The question with no answer, once the permanent with the rule has left the game with its owner
/// while the question was open: what asks then ends the payment.
fn unanswerable<L: Layout>(player: Seat) -> Decision<L> {
    let prompt = Prompt::new(Purpose::PhyrexianCost);
    Decision::options(player, DecisionKind::Mode, Default::default(), prompt)
}

/// Records the answer `n` to [`CastStep::ColorForLife`] in `c`.
#[cold]
#[inline(never)]
pub(super) fn answer<L: Layout>(s: &State<L>, t: &GameTable, c: &mut Casting<L>, n: u8) {
    let color = in_force(s, t, c.player).expect("the rule that asked");
    *c = c.with_life_for(color, n);
}

/// `cost` once `player` has chosen how many of its symbols to pay with life, as an effect that
/// resolves asks for it, and paid that life. They can pay the cost for what `paying` says, which
/// also says how much life they pay after it.
#[inline]
pub(super) fn choose<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    cost: ManaCost,
    paying: Paying<L>,
) -> Result<ManaCost, Stop> {
    match color(game.state, game.table, player) {
        Some(color) if cost.symbols_of(color) > 0 => {
            choose_number(game, resolution, player, (color, cost), paying)
        }
        _ => Ok(cost),
    }
}

#[cold]
#[inline(never)]
fn choose_number<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    (color, cost): (ManaColor, ManaCost),
    paying: Paying<L>,
) -> Result<ManaCost, Stop> {
    let (s, t, beside) = (&*game.state, game.table, paying.owes());
    let cost = cost.paying_life_of(color, 0);
    let numbers = numbers(
        s,
        t,
        player,
        (color, cost),
        beside.into(),
        &mut |_, left, life| {
            let paying = paying.owing(beside.saturating_add(life));
            mana::payable(
                s,
                t,
                player,
                as_paid(s, t, player, left)?,
                Bitboard::EMPTY,
                paying,
            )
        },
    )?;
    let n = if pays_none::<L>(&numbers) {
        0
    } else {
        let numbers = numbers.iter().filter_map(|&option| {
            if let Opt::Number(n) = option {
                Some(n)
            } else {
                None
            }
        });
        let prompt = prompt(color, cost);
        choices::number(game, resolution, player, numbers, prompt)?.to_u8_saturating()
    };
    let left = cost.paying_life_of(color, n);
    pay_life(game, player, n)?;
    Ok(left)
}

/// `player` pays 2 life for each of `symbols` symbols.
fn pay_life<L: Layout>(game: &mut Game<'_, L>, player: Seat, symbols: u8) -> Result<(), Full> {
    if symbols == 0 {
        return Ok(());
    }
    let amount = L::Life::try_from_u64(2 * u64::from(symbols)).ok_or(Full::here())?;
    life::pay(game, player, amount)
}
