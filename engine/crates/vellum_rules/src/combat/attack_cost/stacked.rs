//! Whether one more pick of the attack declaration can be paid for when it is one token of a
//! stack (see [CR 508.1f], see [CR 508.1i]). That token taps as it attacks, so it makes no mana
//! for the cost, while the other tokens of its stack still do.
//!
//! [CR 508.1f]: https://yawgatog.com/resources/magic-rules/#R5081f
//! [CR 508.1i]: https://yawgatog.com/resources/magic-rules/#R5081i
//!
//! Implements: none. Asks for `combat::attack_cost`, its parent module.

use super::AttackCosts;
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;
use crate::zones::tokens::stack::split_one;
use vellum_kernel::stacks::TokenMultiplicity as _;

impl<L: Layout> AttackCosts<L> {
    /// Whether the `n` creatures attacking at a cost can be paid for when the creature in `slot`
    /// attacks beside `declared`.
    pub(in crate::combat) fn pays_with_pick(
        &self,
        s: &State<L>,
        t: &GameTable,
        n: u64,
        declared: Bitboard<L::Slot>,
        slot: L::Slot,
    ) -> Result<bool, Full> {
        if L::Multiplicity::SUPPORTED && s.multiplicity(slot) > 1 {
            return pays_with_token(s, t, n, declared, slot);
        }
        let mut with_pick = declared;
        with_pick.insert(slot);
        self.pays(s, t, n, with_pick)
    }
}

/// [`AttackCosts::pays_with_pick`] of one token of the stack in `slot`, asked of a copy of the
/// game with that token split off, as picking it splits it: every way of paying then counts one
/// token fewer of the stack.
#[cold]
#[inline(never)]
fn pays_with_token<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    n: u64,
    mut declared: Bitboard<L::Slot>,
    slot: L::Slot,
) -> Result<bool, Full> {
    let mut after = s.clone();
    declared.insert(split_one(&mut after, &mut Sink::off(), slot)?);
    match AttackCosts::of(&after, t)? {
        Some(costs) => costs.pays(&after, t, n, declared),
        None => Ok(true),
    }
}
