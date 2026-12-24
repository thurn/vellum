//! What a payment's plans do beyond tapping permanents for mana, and the checks on plans that
//! read only that.
//!
//! Implements: none. Shares the answers of a payment's checks.

use super::super::Taps;
use super::super::solver::PlanRef;
use super::{CLASS_CONSUMED, CLASS_COSTLY, CLASS_HAND, Sources};
use crate::fixed::Full;
use crate::layout::Layout;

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
