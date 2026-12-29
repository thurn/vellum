//! Mana whose rider lasts for the turn it is made in ([`Rider::TriggersThisTurn`]).
//!
//! Implements: none. Drops riders whose turn is over.

use vellum_card::Rider;

use crate::fixed::Full;
use crate::layout::{Layout, Number as _, Queue as _, Table as _};
use crate::state::State;
use crate::table::GameTable;

impl<L: Layout> State<L> {
    /// Makes plain mana, as a turn begins, of the mana in each pool that would trigger an ability
    /// "when you spend this mana ... this turn" of the turn before. Only an effect that keeps
    /// unspent mana leaves any in a pool ([`crate::Capability::KeepsUnspentMana`]). Such mana pays
    /// for anything ([`Rider::TriggersThisTurn`]), so it loses the trigger and the memory of
    /// what made it.
    ///
    /// # Errors
    ///
    /// [`Full`] when the pool's count of its color would overflow [`Layout::Mana`].
    #[cold]
    #[inline(never)]
    pub(crate) fn end_turns_riders(&mut self, t: &GameTable) -> Result<(), Full> {
        for p in self.players.as_mut_slice() {
            let mut i = 0;
            while let Some(&mana) = p.remembered.as_slice().get(i) {
                let ends = !mana.restriction.kept()
                    && matches!(
                        t.restriction(mana.restriction).rider,
                        Some(Rider::TriggersThisTurn { .. })
                    );
                if ends {
                    let held = &mut p.mana[mana.color];
                    *held = held.checked_add(L::Mana::ONE).ok_or(Full::here())?;
                    p.remembered.remove(i);
                } else {
                    i += 1;
                }
            }
        }
        Ok(())
    }
}
