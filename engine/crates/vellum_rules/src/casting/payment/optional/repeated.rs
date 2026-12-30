//! The payments that may be repeated or have a bounded X.
//!
//! CR 118.12 belongs to the parent module's parent.
//!
//! Implements: none. The parent module asks for these.

use vellum_card::Players;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::super::super::color_for_life::payable;
use super::super::{may_pay, pay_owing};
use super::{has_left, may_pay_x};
use crate::Resolution;
use crate::bitboard::Bitboard;
use crate::card::{Prompt, Purpose, Stop};
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::interpret::{Outcome, Run, choices};
use crate::layout::Layout;
use crate::mana;
use crate::replacement::event::Event;

/// [`vellum_card::Effect::MayPayUpTo`], [`vellum_card::Effect::MayPayAnyTimes`] and
/// [`vellum_card::Effect::MayPayBoundedX`], the payments that may be repeated or have an X. "X can't be greater than [max]" bounds the X that
/// [`may_pay_x`] offers, with the bound read now (see CR 608.2h). Where it is 0 the only
/// payment is {0}, which does nothing here, so nobody is asked.
#[cold]
#[inline(never)]
pub(crate) fn may_pay_repeated<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: vellum_card::Effect,
) -> Result<Outcome<L>, Stop> {
    if let vellum_card::Effect::MayPayUpTo { player, cost, most } = effect {
        return may_pay_up_to(run, player, cost, most);
    }
    if let vellum_card::Effect::MayPayAnyTimes { player, cost } = effect {
        return may_pay_any_times(run, player, cost.mana);
    }
    let vellum_card::Effect::MayPayBoundedX { player, cost, max } = effect else {
        unreachable!("only the repeated and bounded payments are dispatched here")
    };
    let Some(player) = run.one(player) else {
        return Ok(Outcome::NOTHING);
    };
    let max = run.scene().amount(*max)?.to_u64();
    if max == 0 || has_left(run.state(), player) {
        return Ok(Outcome::NOTHING);
    }
    may_pay_x(run, player, cost, max)
}

/// A player pays the mana `cost` any number of times as an effect resolves (see CR 118.12 and
/// see CR 608.2g): they are asked after each payment whether to pay again, until they say no or
/// can't pay ([CR 118.3]): "A player can't pay a cost without having the necessary resources to
/// pay it fully." The outcome's count is the number of payments, for [`vellum_card::Amount::ThatMany`], and
/// `did` is one or more, so that "when you pay this cost one or more times" triggers once
/// (see CR 603.12a). The load check refuses a cost of no mana, so the asking ends.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
fn may_pay_any_times<L: Layout>(
    run: &mut Run<'_, '_, L>,
    who: Players,
    cost: vellum_card::ManaCost,
) -> Result<Outcome<L>, Stop> {
    let Some(player) = run.one(who) else {
        return Ok(Outcome::NOTHING);
    };
    let (game, resolution) = run.resolving();
    let none = Bitboard::EMPTY;
    let prompt = Prompt::new(Purpose::MayPay);
    let mut times = L::Count::ZERO;
    while may_pay(game, resolution, player, cost, prompt, none)? {
        times = times
            .checked_add(L::Count::from(1u8))
            .ok_or_else(Full::here)?;
    }
    Ok(Outcome {
        did: times > L::Count::ZERO,
        ..Outcome::of_count(none, times)
    })
}

/// `cost` repeated `times` times, or `None` if any symbol count would overflow.
fn repeated_mana_cost(cost: vellum_card::ManaCost, times: u8) -> Option<vellum_card::ManaCost> {
    if times == 0 {
        return Some(vellum_card::ManaCost::NONE);
    }
    let mut sum = vellum_card::ManaCost::NONE;
    sum.generic = cost.generic.checked_mul(times)?;
    for (slot, each) in sum.symbols.iter_mut().zip(cost.symbols) {
        *slot = each.checked_mul(times)?;
    }
    sum.x = cost.x.checked_mul(times)?;
    for (pair, count) in cost.hybrid.pairs() {
        let index = vellum_card::Hybrid::pair(pair)?;
        let total = count.checked_mul(times)?;
        sum.hybrid = sum.hybrid.with_count(index, total);
        if sum.hybrid.count(index) != total {
            return None;
        }
    }
    if cost.hybrid.has_monocolored() {
        for _ in 0..times {
            let (mono, more) = sum.hybrid.monocolored().plus(cost.hybrid.monocolored());
            sum.hybrid = sum.hybrid.with_monocolored(mono);
            sum.generic = sum.generic.checked_add(more)?;
        }
    }
    if cost.hybrid.has_colorless_hybrid() {
        let counts = std::array::from_fn(|color| {
            (cost.hybrid.colorless_hybrid(color)).saturating_mul(times)
        });
        sum.hybrid = sum.hybrid.with_colorless_hybrid(counts);
    }
    if cost.hybrid.takes_colorless() {
        sum.hybrid = sum.hybrid.with_colorless(true);
    }
    Some(sum)
}

/// The most times, up to `most`, that `player` can pay `cost` in one payment, so that no more
/// objects are chosen than a price for each of them can be paid for (see [CR 118.3]).
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(crate) fn most_payable<L: Layout>(
    s: &crate::state::State<L>,
    t: &crate::table::GameTable,
    player: Seat,
    cost: vellum_card::ManaCost,
    most: u32,
) -> Result<u32, Full> {
    let paying = mana::Paying::NOTHING.with_colorless(mana::has_colorless_symbol(&cost));
    let mut affordable = 0;
    for times in (1..=u8::MAX).take_while(|&times| u32::from(times) <= most) {
        let Some(total) = repeated_mana_cost(cost, times) else {
            break;
        };
        if !payable(s, t, player, total, Bitboard::EMPTY, paying)? {
            break;
        }
        affordable = u32::from(times);
    }
    Ok(affordable)
}

/// A player may pay `cost` up to `most` times as an effect resolves (see CR 118.12 and see CR 608.2g).
/// A player who cannot pay `cost` even once is not asked ([CR 118.3]): "A player can't pay a
/// cost without having the necessary resources to pay it fully." Otherwise they choose a count
/// from 0 to the most they can afford (at most `most`) via [`Purpose::PayUpTo`], pay `cost`
/// that many times, and the outcome records both the count paid (for [`vellum_card::Amount::ThatMany`]) and
/// whether they paid one or more times (`did: times > 0`). "Its controller may pay" is a question
/// about that object, which tells it from the same question about the next one.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
#[cold]
#[inline(never)]
pub(crate) fn may_pay_up_to<L: Layout>(
    run: &mut Run<'_, '_, L>,
    who: Players,
    cost: vellum_card::ManaCost,
    most: u8,
) -> Result<Outcome<L>, Stop> {
    if most == 0 {
        return Ok(Outcome::NOTHING);
    }
    let Some(player) = run.one(who) else {
        return Ok(Outcome::NOTHING);
    };
    let about = if let Players::ControllerOf(of) = who {
        run.scene().objects(of)
    } else {
        Bitboard::EMPTY
    };
    let (game, resolution) = run.resolving();
    if has_left(game.state, player) {
        return Ok(Outcome::NOTHING);
    }
    pay_up_to(game, resolution, player, (cost, most), about)
}

/// [`may_pay_up_to`] for a player already named, asked about `about`.
#[cold]
#[inline(never)]
pub(crate) fn pay_up_to<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    (cost, most): (vellum_card::ManaCost, u8),
    about: Bitboard<L::Slot>,
) -> Result<Outcome<L>, Stop> {
    let none = Bitboard::EMPTY;
    let paying = mana::Paying::NOTHING.with_colorless(mana::has_colorless_symbol(&cost));
    let mut max_affordable = 0_u8;
    for k in 1..=most {
        let Some(total) = repeated_mana_cost(cost, k) else {
            break;
        };
        if !payable(game.state, game.table, player, total, none, paying)? {
            break;
        }
        max_affordable = k;
    }
    if max_affordable == 0 {
        return Ok(Outcome::NOTHING);
    }
    let prompt = Prompt::new(Purpose::PayUpTo)
        .cost(cost)
        .count(u16::from(most));
    let times = choices::number_about(
        game,
        resolution,
        player,
        (0..=max_affordable).map(L::Count::from),
        prompt,
        about,
    )?;
    if times > L::Count::ZERO {
        let n = u8::try_from(times.to_u64()).map_err(|_| Full::here())?;
        let total = repeated_mana_cost(cost, n).ok_or_else(Full::here)?;
        pay_owing(game, resolution, player, total, paying)?;
        game.sink.note(Event::ResolutionPayment {
            player,
            item: resolution.entry.clone(),
        });
    }
    Ok(Outcome {
        did: times > L::Count::ZERO,
        ..Outcome::of_count(none, times)
    })
}
