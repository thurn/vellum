//! How many creatures the active player can pay for to attack one player or planeswalker.
//!
//! Implements: none. The parent module declares what attacking costs.

use super::{
    Funds, Summed, attack_cost_of, attack_life_of, pays_total, plus, tapping, times, total_with,
};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::state::{AttackTarget, State};
use crate::table::GameTable;

/// How many creatures more, at most `most`, the active player can pay for to attack `target` beside
/// `attackers`, none of them tapping for mana. All of `most` where that costs nothing.
#[cold]
#[inline(never)]
pub(in crate::combat) fn affordable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    attackers: Bitboard<L::Slot>,
    target: AttackTarget<L>,
    most: u64,
) -> Result<u64, Full> {
    let each = attack_cost_of(s, t, target)?;
    let symbols = attack_life_of(s, t, target)?;
    if each.is_zero() && symbols.is_zero() {
        return Ok(most);
    }
    let funds = Funds::<L>::of(s, t, s.turn().active())?;
    let owed = total_with(s, t, attackers, None, Summed::Mana)?;
    let life = total_with(s, t, attackers, None, Summed::Life)?;
    for many in 1..=most {
        let total = plus(owed, times(each, many)?)?;
        let life = plus(life, times(symbols, many)?)?;
        if !pays_total(s, t, &funds, (total, life), tapping(s, attackers))? {
            return Ok(many - 1);
        }
    }
    Ok(most)
}
