//! Unspent mana that one player loses and another adds: "that player loses all unspent mana and you
//! add the mana lost this way".
//!
//! See [CR 106.13]: "One card (Drain Power) causes one player to lose unspent mana and another to add
//! "the mana lost this way." (Note that these may be the same player.) This empties the former
//! player's mana pool and causes the mana emptied this way to be put into the latter player's mana
//! pool. Which permanents, spells, and/or abilities produced that mana are unchanged, as are any
//! restrictions or additional effects associated with any of that mana."
//!
//! Implements: none. Moves mana between the pools as the rules say.
//!
//! [CR 106.13]: https://yawgatog.com/resources/magic-rules/#R10613

use super::{REMEMBERED_MANA, RememberedMana, RestrictionId};
use crate::event::Event;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _, Queue as _};
use crate::object::ObjectRef;
use crate::player::ManaPool;
use crate::state::State;
use vellum_card::ManaColor;

/// The unspent mana that a player lost ([`State::take_unspent_mana`]), for another to add.
#[derive(Clone, Debug, Default)]
pub struct TakenMana<L: Layout> {
    mana: ManaPool<L>,
    remembered: L::Queue<RememberedMana<L>, REMEMBERED_MANA>,
}

impl<L: Layout> State<L> {
    /// `player` loses all their unspent mana ([`State::lose_unspent_mana`]), which is returned.
    #[cold]
    #[inline(never)]
    pub fn take_unspent_mana(&mut self, player: Seat) -> TakenMana<L> {
        let p = self.player(player);
        let taken = TakenMana {
            mana: p.mana,
            remembered: p.remembered.clone(),
        };
        self.lose_unspent_mana(player);
        taken
    }

    /// `player` adds the mana that `taken` holds, with what restricts it and which permanents made
    /// it. "Until end of turn, you don't lose this mana as steps and phases end" was said to the
    /// player who lost it, so it empties from this pool as any other mana does. `source` is the spell
    /// or ability that adds it, and `note` is told of each event.
    ///
    /// # Errors
    ///
    /// [`Full`] when the pool has no room for it.
    #[cold]
    #[inline(never)]
    pub fn add_taken_mana(
        &mut self,
        player: Seat,
        source: Option<ObjectRef<L>>,
        taken: &TakenMana<L>,
        mut note: impl FnMut(Event<L>),
    ) -> Result<(), Full> {
        for color in ManaColor::ALL {
            let amount = taken.mana[color];
            if !amount.is_zero() {
                note(self.add_mana(player, source, color, amount)?);
            }
        }
        for &mana in taken.remembered.as_slice() {
            if mana.restriction == RestrictionId::MARKED {
                let count = u64::from(mana.chosen_type);
                self.add_marker(player, mana.color, mana.marks, count, mana.maker)?;
            } else if !mana.restriction.kept() {
                let restriction = mana.restriction.unkept();
                let mana = RememberedMana {
                    restriction,
                    ..mana
                };
                note(self.add_remembered_mana(player, source, mana)?);
            }
        }
        Ok(())
    }
}
