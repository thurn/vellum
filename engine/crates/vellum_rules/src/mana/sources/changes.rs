//! What a payment's plans do beyond tapping permanents for mana, and the checks on plans that
//! read only that.
//!
//! Implements: none. Shares the answers of a payment's checks.

use super::super::rich::RichActivation;
use super::super::solver::PlanRef;
use super::super::{Paying, Taps};
use super::{CLASS_CONSUMED, CLASS_COSTLY, CLASS_HAND, Sources};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::State;
use crate::table::GameTable;

/// The flags of a class whose sources a payment changes beyond tapping them: it sacrifices
/// them, exiles them from the hand, or does more as their mana ability says ("This land deals
/// 2 damage to you.").
pub(super) const CHANGES: u8 = CLASS_CONSUMED | CLASS_COSTLY | CLASS_HAND;

/// The answers of a check on one payment's plans that tapping permanents for mana cannot
/// change, kept by what each plan does beyond tapping ([`Sources::changes`]). Plans that
/// differ only in which lands they tap then share one answer: a payment with a Lotus Petal
/// among twenty lands asks the check twice, with the Petal and without it, instead of once
/// per plan, each a copy of the state paid by that plan.
pub(crate) struct ByChanges<L: Layout> {
    known: Vec<(Taps<L>, bool)>,
}

impl<L: Layout> ByChanges<L> {
    pub(crate) fn new() -> Self {
        Self { known: Vec::new() }
    }

    /// `check`'s answer for `plan`, from an earlier plan of `sources` that does the same
    /// beyond tapping if there was one. The caller's check must read nothing that tapping a
    /// permanent changes.
    pub(crate) fn answer(
        &mut self,
        sources: &Sources<L>,
        plan: PlanRef<'_, L>,
        check: impl FnOnce() -> Result<bool, Full>,
    ) -> Result<bool, Full> {
        let Some(key) = sources.changes(plan) else {
            return check();
        };
        if let Some(&(_, known)) = self.known.iter().find(|(k, _)| *k == key) {
            return Ok(known);
        }
        let answer = check()?;
        self.known.push((key, answer));
        Ok(answer)
    }
}

/// The sources `player` could use for `paying`, with none of `exclude`, that a mana ability takes
/// more from than a tap: it sacrifices or exiles them, or removes counters from them. Another cost
/// can't be paid with what it took.
pub(crate) fn used_up<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    exclude: Bitboard<L::Slot>,
    paying: Paying<L>,
) -> Result<Bitboard<L::Slot>, Full> {
    let sources = Sources::of(s, t, player, exclude, paying)?;
    let classes = (sources.classes().iter())
        .filter(|class| class.is_consumed() || class.is_hand())
        .map(|class| class.members);
    let extras = (sources.extras.iter())
        .filter(|extra| extra.activations.iter().any(RichActivation::uses_up))
        .map(|extra| extra.members);
    Ok(classes
        .chain(extras)
        .fold(Bitboard::EMPTY, |all, members| all | members))
}
