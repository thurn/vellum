//! The amounts an [`Effect::Unless`] reads only as it resolves: generic mana, life, the
//! payer's own counters and the source's. The generic mana of an [`Effect::MayPay`] too.
//!
//! CR 118.12 belongs to the parent module.
//!
//! Implements: none. The amounts are those of the parent module's instructions.

use vellum_card::{Amount, Cost, CostAction, CostPart, CounterKind, ManaColor, Players, Removed};
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::super::own_mana_cost;
use super::optional::{
    may_pay_counters, may_pay_counters_for, may_pay_mana_and_life, may_remove_counters,
};
use super::{
    UNLESS, has_left, may_pay, may_pay_for, may_pay_life, unless_about, unless_life_about,
};
use crate::bitboard::Bitboard;
use crate::card::{ManaCost, Prompt, Purpose, Stop};
use crate::continuous::rule_change;
use crate::ids::Seat;
use crate::interpret::{Run, choices};
use crate::layout::Layout;
use crate::zones::counters;
use vellum_card::Effect;

/// Whether the words of `cost` have {X} in them: "{X}", or "{X}, where X is this creature's power" for
/// an amount, but not "{1} for each card in your graveyard" or "{2} plus an additional {1} for
/// each Faerie you control".
fn asks_for_x(cost: &Cost) -> bool {
    cost.mana.x > 0
        || (cost.parts().iter()).any(|part| {
            matches!(part, CostPart::GenericFor(amount)
            if !matches!(
                amount,
                Amount::Count(_)
                    | Amount::Times(_, Amount::Count(_))
                    | Amount::Plus(_, Amount::Count(_) | Amount::Party(Players::You))
            ))
        })
}

/// Offers `player` the mana cost of the one spell in `about`, with the value announced for its
/// {X} (see [CR 202.3e]): "X is treated as 0 while the object is not on the stack, and X is
/// treated as the number chosen for it while the object is on the stack." Returns whether they
/// paid. A spell with no mana cost can't be paid
/// for (see [CR 118.6]).
///
/// [CR 118.6]: https://yawgatog.com/resources/magic-rules/#R1186
/// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
#[cold]
#[inline(never)]
pub(crate) fn may_pay_spell_cost<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    about: Bitboard<L::Slot>,
) -> Result<bool, Stop> {
    let table = run.game().table;
    let s = run.state();
    let Some(slot) = about.min(|slot| slot) else {
        return Ok(false);
    };
    let x = (s.stack().iter())
        .find(|entry| entry.spell().is_some_and(|spell| spell.slot == slot))
        .map_or(0, |entry| entry.x.to_u64());
    let Some(cost) = own_mana_cost::of_spell(s, table, slot, x) else {
        return Ok(false);
    };
    if has_left(s, player) {
        return Ok(false);
    }
    unless_mana_or_life(run, player, cost, about)
}

/// Offers `player` the mana cost of the object with the resolving ability ("unless you pay its mana
/// cost") and returns whether they paid. An object with no mana cost, a token say, has a cost that
/// can't be paid (see [CR 118.6]): "attempting to pay an unpayable cost is an illegal action." Each
/// Phyrexian symbol may be paid with 2 life (see [CR 107.4f]), so a player who declines to pay all of
/// them with mana is offered each cost with one more of them paid with life.
///
/// [CR 107.4f]: https://yawgatog.com/resources/magic-rules/#R1074f
/// [CR 118.6]: https://yawgatog.com/resources/magic-rules/#R1186
#[cold]
#[inline(never)]
pub(super) fn unless_its_mana_cost<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
) -> Result<bool, Stop> {
    let table = run.game().table;
    let source = run.scene().source().map(|source| source.slot);
    let Some(cost) = source.and_then(|slot| own_mana_cost::to_pay(run.state(), table, slot)) else {
        return Ok(false);
    };
    let about = unless_about(run, effect);
    unless_mana_or_life(run, player, cost, about)
}

/// Offers `player` the mana cost `cost`, and returns whether they paid: as it is, and then for a
/// player who declines, with one more of its Phyrexian symbols paid with life each time.
pub(super) fn unless_mana_or_life<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    cost: ManaCost,
    about: Bitboard<L::Slot>,
) -> Result<bool, Stop> {
    let (game, resolution) = run.resolving();
    for symbols in 0..=cost.phyrexian() {
        let mana = cost.paying_life(symbols);
        let paid = if symbols == 0 {
            may_pay(game, resolution, player, mana, UNLESS, about)?
        } else {
            may_pay_mana_and_life(game, resolution, player, mana, 2 * symbols, about)?
        };
        if paid {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `more` generic mana beside the mana of `cost`, for "unless its controller pays {X}" and "{1}
/// for each card in your graveyard" (see [CR 107.3a]): "While a spell is on the stack, any X in its
/// mana cost ... equals the announced value." The question names the amount, and {0} is asked for
/// too, since paying it takes the player's acknowledgment (see CR 118.5). Returns whether
/// `player` paid.
///
/// [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
#[cold]
#[inline(never)]
pub(super) fn unless_generic<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
    more: u64,
    cost: Cost,
) -> Result<bool, Stop> {
    let Some(mana) = with_generic(&cost, more) else {
        return Ok(false);
    };
    let about = unless_about(run, effect);
    let (game, resolution) = run.resolving();
    let paying = crate::mana::Paying::NOTHING.with_x(asks_for_x(&cost));
    may_pay_for(game, resolution, player, mana, UNLESS, about, paying)
}

/// "Sacrifice this enchantment unless you pay {G} for each wind counter on it": as many mana of
/// the colour as the amount says now, all paid at once or none, asked for though it is {0} (see
/// CR 118.5). The counters of a source that has left are those it last had (see [CR 608.2h]).
/// Returns whether `player` paid; a cost too large to write down is one nobody can pay.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(super) fn unless_mana_for_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
    color: ManaColor,
    amount: Amount,
) -> Result<bool, Stop> {
    let Some(mana) = colored_for_each(run, color, amount)? else {
        return Ok(false);
    };
    let about = unless_about(run, effect);
    let (game, resolution) = run.resolving();
    may_pay(game, resolution, player, mana, UNLESS, about)
}

/// The mana of `cost` with `more` generic mana beside it. A cost keeps its generic part in a byte, so
/// more than that is a cost nobody can pay, and none here.
fn with_generic(cost: &Cost, more: u64) -> Option<ManaCost> {
    let generic = u64::from(cost.mana.generic).saturating_add(more);
    Some(ManaCost {
        generic: u8::try_from(generic).ok()?,
        x: 0,
        ..cost.mana
    })
}

/// As many mana of `color` as `amount` says now, or `None` for a cost too large to write down.
fn colored_for_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    color: ManaColor,
    amount: Amount,
) -> Result<Option<ManaCost>, Stop> {
    let Ok(count) = u8::try_from(run.scene().amount(amount)?.to_u64()) else {
        return Ok(None);
    };
    let mut mana = ManaCost::default();
    mana.symbols[color.index()] = count;
    Ok(Some(mana))
}

/// "That player may ... pay {U} for each creature chosen this way", offered by an
/// [`Effect::MayPay`] and paid all at once or not at all. Returns whether `player` paid.
#[cold]
#[inline(never)]
pub(super) fn may_pay_mana_for_each<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    color: ManaColor,
    amount: Amount,
) -> Result<bool, Stop> {
    let Some(mana) = colored_for_each(run, color, amount)? else {
        return Ok(false);
    };
    let (game, resolution) = run.resolving();
    may_pay_for(
        game,
        resolution,
        player,
        mana,
        Prompt::new(Purpose::MayPay),
        Bitboard::EMPTY,
        crate::mana::Paying::NOTHING,
    )
}

/// The generic mana of an [`Effect::MayPay`] that is an amount, read as the instruction is reached:
/// "you may pay {X}", where X is the mana value of the ability's target. {0} is asked for too (see
/// [CR 118.5]): "The action necessary for a player to pay such a cost is the player's
/// acknowledgment that they are paying it." Returns whether `player` paid.
///
/// [CR 118.5]: https://yawgatog.com/resources/magic-rules/#R1185
#[cold]
#[inline(never)]
pub(super) fn may_pay_generic_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    amount: Amount,
    cost: Cost,
) -> Result<bool, Stop> {
    let more = run.scene().amount(amount)?.to_u64();
    let Some(mana) = with_generic(&cost, more) else {
        return Ok(false);
    };
    let (game, resolution) = run.resolving();
    let paying = crate::mana::Paying::NOTHING.with_x(asks_for_x(&cost));
    let prompt = Prompt::new(Purpose::MayPay);
    may_pay_for(
        game,
        resolution,
        player,
        mana,
        prompt,
        Bitboard::EMPTY,
        paying,
    )
}

/// The life of an [`Effect::Unless`] that is an amount, read as the ability resolves: "Ward—Pay
/// life equal to Raubahn's power." The permanent that has left is read as it last was
/// (see [CR 608.2h]): "if it's no longer in that zone, ... the effect uses the object's last known
/// information." Returns whether `player` paid.
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
#[cold]
#[inline(never)]
pub(super) fn unless_life_for<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
    amount: Amount,
) -> Result<bool, Stop> {
    let life = run.scene().amount(amount)?.to_i64();
    let life = L::Life::try_from_i64(life).ok_or(crate::fixed::Full::here())?;
    let (prompt, about) = unless_life_about(run, effect);
    let (game, resolution) = run.resolving();
    may_pay_life(game, resolution, player, life, prompt, about)
}

/// Whether `part` pays counters, which [`unless_counters`] asks for: "unless you pay {E}{E}",
/// "unless you pay an amount of {E} equal to its mana value", or "unless you remove two oil
/// counters from it", of the source's own.
pub(super) const fn of_counters(part: &CostPart) -> bool {
    matches!(
        part,
        CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::This(CostAction::RemoveCounters(..))
    )
}

/// The counters of an [`Effect::Unless`]: "unless you pay {E}{E}", or "unless you pay an amount of
/// {E} equal to its mana value", whose amount is read as the ability resolves. The question is about
/// the permanent that a no would tap or sacrifice. Returns whether `player` paid.
#[cold]
#[inline(never)]
pub(super) fn unless_counters<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
    part: &CostPart,
) -> Result<bool, Stop> {
    let about = unless_about(run, effect);
    let outcome = if let CostPart::PayCounters(kind, n) = *part {
        may_pay_counters(run, player, kind, n, about)?
    } else if let CostPart::PayCountersFor(kind, amount) = *part {
        may_pay_counters_for(run, player, kind, *amount, about)?
    } else if let CostPart::This(CostAction::RemoveCounters(Some(kind), Removed::Exactly(n))) =
        *part
    {
        may_remove_counters(run, player, kind, n)?
    } else {
        unreachable!("the instruction asks only for a payment of counters");
    };
    Ok(outcome.did)
}

/// "Ward—Get five poison counters.": `player` is asked whether to get `count` poison counters,
/// which pays the cost (see [CR 122.1]): "A counter is a marker placed on an object or player".
/// A player who can't get poison counters is not asked, since "a player can't pay a cost
/// without having the necessary resources to pay it fully" (see [CR 118.3]). Returns whether
/// `player` paid.
///
/// [CR 118.3]: https://yawgatog.com/resources/magic-rules/#R1183
/// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
#[cold]
#[inline(never)]
pub(super) fn unless_poison<L: Layout>(
    run: &mut Run<'_, '_, L>,
    effect: &'static Effect,
    player: Seat,
    count: u8,
) -> Result<bool, Stop> {
    let about = unless_about(run, effect);
    let (game, resolution) = run.resolving();
    crate::continuous::layers::refresh(game.state, game.table, game.sink)?;
    if rule_change::cant_get_counters(game.state, game.table, player, CounterKind::Poison)
        || !choices::yes_no(
            game,
            resolution,
            player,
            Prompt::pay_counters(CounterKind::Poison, count),
            about,
        )?
    {
        return Ok(false);
    }
    // The payer pays the cost, so the payer is who puts these counters.
    let count = L::Count::from(count);
    counters::give_player_counters(game, player, player, CounterKind::Poison, count)?;
    Ok(true)
}

/// "Unless you mill two cards": `player` is asked whether to mill `count` cards, which pays the
/// cost. A player with fewer cards in the library can't pay it and is not asked (see
/// [CR 701.17b]). The cards are milled at once. Where something sends them elsewhere the cost is
/// still paid. Returns whether `player` paid.
///
/// [CR 701.17b]: https://yawgatog.com/resources/magic-rules/#R70117b
#[cold]
#[inline(never)]
pub(super) fn unless_mills<L: Layout>(
    run: &mut Run<'_, '_, L>,
    player: Seat,
    count: u8,
) -> Result<bool, Stop> {
    if !crate::casting::parts::can_mill(run.state(), player, count) {
        return Ok(false);
    }
    let (game, resolution) = run.resolving();
    let prompt = Prompt::new(Purpose::UnlessMills).count(u16::from(count));
    if !choices::yes_no(game, resolution, player, prompt, Bitboard::EMPTY)? {
        return Ok(false);
    }
    crate::actions::mill::mill(game, player, L::Count::from(count))?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::asks_for_x;
    use vellum_card::{Amount, Cost, CostPart, Objects, Players};

    // Mana to be spent only on costs with {X} can't pay a counted generic cost.
    #[test]
    fn a_fixed_number_plus_a_count_has_no_x() {
        static PARTY: Amount = Amount::Party(Players::You);
        static PARTY_PRICE: Amount = Amount::Plus(1, &PARTY);
        static PARTY_PART: CostPart = CostPart::GenericFor(&PARTY_PRICE);
        static COUNT: Amount = Amount::Count(&Objects::This);
        static PRICE: Amount = Amount::Plus(2, &COUNT);
        static PART: CostPart = CostPart::GenericFor(&PRICE);

        assert!(!asks_for_x(&Cost::part(&PARTY_PART)));
        assert!(!asks_for_x(&Cost::part(&PART)));
    }
}
