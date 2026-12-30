//! The extra copies that a replacement effect adds as a player copies a spell
//! ([`vellum_card::Rewrite::ExtraSpellCopy`]), each of which may get new targets even where the rest
//! keep theirs.
//!
//! Implements: none. Applies the parent module's rules to the copies that a replacement adds.

use vellum_card::ModePicks;
use vellum_kernel::{Number as _, UnsignedNumber as _};

use super::{Copies, TARGETED_BATCH_CAP};
use crate::bitboard::Bitboard;
use crate::card::Stop;
use crate::fixed::Full;
use crate::interpret::Run;
use crate::layout::{Layout, Queue as _};
use crate::query::Copiable;
use crate::replacement::extra_spell_copies;
use crate::state::{Shares, StackEntry};

impl<L: Layout> Copies<L> {
    /// [`Copies::make`] of one spell, with the extra copies that replacement effects add
    /// ([`extra_spell_copies`]). Copying it no times is no copying, so nothing is added.
    pub(super) fn make_replaced(
        &self,
        run: &mut Run<'_, '_, L>,
        original: &StackEntry<L>,
        what: Copiable<L>,
        modes: ModePicks,
        shares: &Shares<L>,
        made: &mut Bitboard<L::Slot>,
    ) -> Result<(), Stop> {
        let count = self.count.to_u64();
        let mut extra = if count == 0 {
            0
        } else {
            extra_spell_copies(run.game(), self.controller)?
        };
        if extra == 0 {
            return self.make(run, original, what, modes, shares, made);
        }
        let total = count.checked_add(extra).ok_or_else(Full::here)?;
        self.make_some(run, original, what, modes, shares, made, total, &mut extra)
    }

    /// Puts `number` copies of the spell `original` on the stack, of which as many as `extra` may
    /// get new targets where the rest keep theirs. The player chooses where among the copies the
    /// extra ones go (see CR 405.3), so each copy in turn is offered new targets until as many as
    /// `extra` have got them, and `extra` counts down those. Past [`TARGETED_BATCH_CAP`] copies the
    /// first ones keep their targets: a player asked for each would never finish.
    #[allow(
        clippy::too_many_arguments,
        reason = "mirrors Copies::make parameters for copies of which only some choose targets"
    )]
    pub(super) fn make_some(
        &self,
        run: &mut Run<'_, '_, L>,
        original: &StackEntry<L>,
        what: Copiable<L>,
        modes: ModePicks,
        shares: &Shares<L>,
        made: &mut Bitboard<L::Slot>,
        number: u64,
        extra: &mut u64,
    ) -> Result<(), Stop> {
        if self.new_targets || *extra == 0 || original.targets.is_empty() {
            let all = self.of_count(number, self.new_targets)?;
            return all.make(run, original, what, modes, shares, made);
        }
        let mut left = number.min(TARGETED_BATCH_CAP);
        let kept = self.of_count(number - left, false)?;
        kept.make(run, original, what, modes, shares, made)?;
        let one = self.of_count(1, true)?;
        while left > 0 && *extra > 0 {
            one.make(run, original, what, modes, shares, made)?;
            left -= 1;
            let changed = (run.state().stack().last())
                .is_some_and(|copy| copy.targets.as_slice() != original.targets.as_slice());
            if changed {
                *extra -= 1;
            }
        }
        let kept = self.of_count(left, false)?;
        kept.make(run, original, what, modes, shares, made)
    }

    /// The same copies, but `count` of each, for which new targets may be chosen if `new_targets`.
    pub(super) fn of_count(&self, count: u64, new_targets: bool) -> Result<Self, Full> {
        Ok(Copies {
            count: L::Count::try_from_u64(count).ok_or_else(Full::here)?,
            controller: self.controller,
            addition: self.addition,
            loyalty: self.loyalty,
            words: self.words,
            new_targets,
        })
    }
}
