//! The mana that cumulative upkeep asks for all the age counters together.
//!
//! Implements: none. The module above declares cumulative upkeep.

use vellum_card::{Hybrid, ManaCost};

use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::casting::color_for_life::{self, payable};
use crate::casting::payment;
use crate::continuous::combat_rules;
use crate::fixed::Full;
use crate::game::{Game, life};
use crate::ids::Seat;
use crate::layout::Layout;
use crate::mana::{KINDS, Paying};
use crate::resolution::Resolution;
use vellum_kernel::Number as _;

/// Two colors, by their places in [`ManaCost::symbols`], and how many symbols that either pays a
/// cost has more than it can hold as hybrid symbols.
type Either = (usize, usize, u8);

/// `player` pays the mana of the resolving ability's cost once for each of `ages` age counters, and
/// with it `life` life in all, or pays neither ([CR 702.24a]): "Partial payments aren't allowed." It
/// is one question with the total, about the permanent `about` that it keeps. Returns how
/// much mana of each kind was spent, or none if they did not pay. {S} is paid with mana of snow sources alone, as in the cost of an activated ability
/// ([`Paying::snowy`]).
///
/// [CR 702.24a]: https://yawgatog.com/resources/magic-rules/#R70224a
pub(super) fn may_pay<L: Layout>(
    game: &mut Game<'_, L>,
    resolution: &mut Resolution<'_, L>,
    player: Seat,
    (ages, life): (u64, u64),
    about: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<Option<[L::Mana; KINDS]>, Stop> {
    let cost = resolution.ability.cost().mana;
    let amount = i64::try_from(life).ok().and_then(L::Life::try_from_i64);
    let amount = amount.ok_or(Full::here())?;
    if life > 0 && !life::can_pay_total(game.state, game.table, player, amount) {
        return Ok(None);
    }
    // The mana abilities leave the life that is paid with the mana (see CR 119.4).
    let owed = u16::try_from(life).map_err(|_| Full::here())?;
    let paying = (paying.snowy(game.table, resolution.ability)).owing(owed);
    let mut pays = |cost: ManaCost| {
        let paying = paying.or_colorless(game.table, &cost);
        payable(
            game.state,
            game.table,
            player,
            cost,
            Bitboard::EMPTY,
            paying,
        )
    };
    // Life pays for a symbol of some color where a rule says so, and for no generic mana.
    let for_life = color_for_life::possible(game.table);
    let Some(total) = payable_total(cost, ages, for_life, &mut pays)? else {
        return Ok(None);
    };
    let spent = payment::may_pay_spent(
        game,
        resolution,
        player,
        total,
        payment::UNLESS.count(owed),
        about,
        paying,
    )?;
    if spent.is_some() && life > 0 {
        life::pay(game, player, amount)?;
    }
    Ok(spent)
}

/// `cost` paid `ages` times, as one cost that `pays` says the player can pay, or none when they
/// can't.
///
/// A choice in the cost is made for each counter ([CR 702.24a]): "If [cost] has choices associated
/// with it, each choice is made separately for each age counter, then either the entire set of costs
/// is paid, or none of them is paid." So each counter's {G/W} stays a hybrid symbol of the total. A
/// cost holds [`Hybrid::MOST`] of a pair of colors, and the symbols past those are asked for as
/// symbols of one color each, split in the first way that the player can pay.
///
/// A total that no cost can hold is one that the player can't pay, unless they can pay the most of
/// it that a cost can hold: [`Full`] then. `life` says whether life may pay for some symbols.
///
/// [CR 702.24a]: https://yawgatog.com/resources/magic-rules/#R70224a
fn payable_total(
    cost: ManaCost,
    ages: u64,
    life: bool,
    pays: &mut dyn FnMut(ManaCost) -> Result<bool, Full>,
) -> Result<Option<ManaCost>, Full> {
    let each = u64::from(cost.mana_value()).max(1);
    let held = ages.min(u64::from(u8::MAX) / each);
    let mut plain = cost;
    let mut hybrid = Vec::new();
    for (colors, count) in cost.hybrid.pairs() {
        let over = (u64::from(count) * held).saturating_sub(Hybrid::MOST.into());
        if over > 0 {
            let pair = Hybrid::pair(colors).expect("a pair of a hybrid cost");
            let first = colors.trailing_zeros();
            let second = (colors & (colors - 1)).trailing_zeros();
            let over = u8::try_from(over).map_err(|_| Full::here())?;
            plain.hybrid = plain.hybrid.with_count(pair, 0);
            hybrid.push((pair, (first as usize, second as usize, over)));
        }
    }
    let mut total: ManaCost = combat_rules::times(plain, held)?;
    let mut over = Vec::new();
    let mut any = 0;
    for (pair, either) in hybrid {
        total.hybrid = total.hybrid.with_count(pair, Hybrid::MOST);
        any += either.2;
        over.push(either);
    }
    // Where only mana pays, the symbols are never harder to pay as generic mana, which spares a
    // player who has too little mana every split.
    let mut least = total;
    least.generic += any;
    if any > 0 && !life && !pays(least)? {
        return Ok(None);
    }
    let found = first_payable(total, &over, pays)?;
    if held < ages && found.is_some() {
        return Err(Full::here());
    }
    Ok(found)
}

/// `cost` with the symbols `over` as symbols of one of their two colors, in the first split of them
/// that `pays`, the most of the first color first.
fn first_payable(
    cost: ManaCost,
    over: &[Either],
    pays: &mut dyn FnMut(ManaCost) -> Result<bool, Full>,
) -> Result<Option<ManaCost>, Full> {
    let Some((&(first, second, n), rest)) = over.split_first() else {
        return Ok(pays(cost)?.then_some(cost));
    };
    for of_second in 0..=n {
        let mut split = cost;
        split.symbols[first] += n - of_second;
        split.symbols[second] += of_second;
        if let Some(found) = first_payable(split, rest, pays)? {
            return Ok(Some(found));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use vellum_card::{ManaCost, mana};

    use super::payable_total;

    /// The total of `cost` for `ages` counters, for a player with `white` and `green` mana.
    fn total(cost: &str, ages: u64, white: u32, green: u32) -> Option<ManaCost> {
        payable_total(mana(cost), ages, false, &mut |cost| {
            let [w, .., g, _] = cost.symbols.map(u32::from);
            let either: u32 = cost.hybrid.total();
            let all = w + g + either + u32::from(cost.generic);
            Ok(w <= white && g <= green && all <= white + green)
        })
        .unwrap()
    }

    #[test]
    fn hybrid_symbols_past_the_most_a_cost_holds_become_symbols_the_player_can_pay() {
        assert_eq!(total("{G/W}", 3, 2, 1), Some(mana("{G/W}{G/W}{G/W}")));
        let seven = mana("{G/W}{G/W}{G/W}{G/W}{G/W}{G/W}{G/W}");
        assert_eq!(total("{G/W}", 7, 0, 7), Some(seven));
        assert_eq!(total("{G/W}", 7, 0, 6), None);
        let with = |more| Some(seven.plus(mana(more)));
        assert_eq!(total("{G/W}", 9, 0, 9), with("{G}{G}"));
        assert_eq!(total("{G/W}", 9, 9, 0), with("{W}{W}"));
        assert_eq!(total("{G/W}", 9, 1, 8), with("{W}{G}"));
        assert_eq!(total("{G/W}", 9, 4, 4), None);
    }

    #[test]
    fn a_total_no_cost_holds_is_not_payable() {
        assert_eq!(total("{G/W}", 1_000, 100, 100), None);
        assert_eq!(total("{S}", 3, 2, 1), Some(mana("{S}{S}{S}")));
    }
}
