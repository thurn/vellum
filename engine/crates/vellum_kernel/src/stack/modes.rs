//! The modes chosen for a modal spell or ability on the stack, and those an object remembers
//! were chosen for its triggered ability before.
//!
//! Implements: none. Stores the modes CR 700.2a has chosen, which the rules choose.

use vellum_card::{ModeIx, ModePicks};

use super::{StackEntry, StackItem};
use crate::fixed::Full;
use crate::layout::Layout;
use crate::memos::Memo;
use crate::state::{AbilityRef, State, TriggeredAbility};

/// The modes chosen for a modal triggered ability on the stack ([`StackEntry::modes`]), a bit
/// each by the mode's printed place. A triggered ability chooses each mode at most once (the
/// card table refuses one that may repeat a mode), so one byte says them all, which fits where
/// a [`ModePicks`] would make every entry larger.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TriggerModes(u8);

const _: () = assert!(ModePicks::MAX_MODES == 8);

impl TriggerModes {
    fn of(picks: ModePicks) -> Self {
        Self(picks.iter().fold(0, |modes, mode| modes | 1 << mode.get()))
    }

    /// The modes as picks, in printed order.
    fn picks(self) -> ModePicks {
        (0..8)
            .filter(|mode| self.0 & (1 << mode) != 0)
            .fold(ModePicks::default(), |picks, mode| {
                picks.with(ModeIx::new(mode))
            })
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.0 == 0
    }
}

/// Hashes as the derived hash did before an activated ability had modes and a paid object,
/// and an activated ability's modes only when some were chosen and its paid object only when
/// it has one: a game with neither hashes as it did (`vellum_bench` pins the hashes of its corpus).
impl<L: Layout> std::hash::Hash for StackItem<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        std::mem::discriminant(self).hash(h);
        match self {
            StackItem::Spell {
                object,
                controller,
                card,
                face,
                costs,
                paid,
            } => {
                object.hash(h);
                controller.hash(h);
                card.hash(h);
                face.hash(h);
                costs.hash(h);
                // What a cost took, only where a permanent reads it as it enters.
                if let Some(paid) = paid {
                    paid.hash(h);
                }
            }
            StackItem::Activated { of, modes, paid } => {
                of.hash(h);
                if !modes.is_empty() {
                    modes.hash(h);
                }
                // What a cost took, only where an ability's effect reads it.
                if let Some(paid) = paid {
                    paid.hash(h);
                }
            }
            StackItem::Triggered { of, info } => {
                of.hash(h);
                info.hash(h);
            }
        }
    }
}

impl<L: Layout> State<L> {
    /// The modes chosen for the spell or ability of `entry`: a spell's object remembers them,
    /// and an ability's entry holds them. None for one that is not
    /// modal, or whose modes are not chosen yet.
    pub fn entry_modes(&self, entry: &StackEntry<L>) -> ModePicks {
        match entry.item {
            StackItem::Spell { object, .. } => self.spell_modes(object.slot),
            StackItem::Activated { modes, .. } => modes,
            StackItem::Triggered { .. } => entry.modes.picks(),
        }
    }

    /// Records the modes chosen for the spell or ability being cast, activated or put on the
    /// stack, the top of the stack.
    pub fn choose_modes(&mut self, picks: ModePicks) -> Result<(), Full> {
        let entry = self.casting_mut();
        match &mut entry.item {
            // A spell may choose no mode within a budget of pawprints (see CR 700.2i), and has
            // nothing to remember then: `spell_modes` finds none.
            StackItem::Spell { .. } if picks.is_empty() => Ok(()),
            StackItem::Spell { object, .. } => {
                let slot = object.slot;
                self.remember(slot, Memo::Modes(picks))
            }
            StackItem::Activated { modes, .. } => {
                *modes = picks;
                Ok(())
            }
            StackItem::Triggered { .. } => {
                entry.modes = TriggerModes::of(picks);
                Ok(())
            }
        }
    }

    /// The modes the source of the triggered ability `of` remembers were chosen for it, a bit
    /// each by the mode's printed place: since the turn began with `this_turn`
    /// ([`Memo::ModeChosenThisTurn`]), else since the source came to be ([`Memo::ModeChosen`]).
    /// None for an ability with no source, or whose source has left its zone and is a new
    /// object (see CR 400.7).
    pub fn modes_chosen_before(&self, of: &AbilityRef<L, TriggeredAbility>, this_turn: bool) -> u8 {
        let Some(source) = of.source.filter(|&source| self.is_current(source)) else {
            return 0;
        };
        let mut chosen = 0;
        for memo in self.memos(source.slot).iter() {
            let (ability, mode, lasts_the_turn) =
                if let Memo::ModeChosenThisTurn { ability, mode } = memo {
                    (ability, mode, true)
                } else if let Memo::ModeChosen { ability, mode } = memo {
                    (ability, mode, false)
                } else {
                    continue;
                };
            if ability == of.ability.number() && lasts_the_turn == this_turn {
                chosen |= 1 << mode.get();
            }
        }
        chosen
    }

    /// Has the source of the triggered ability `of` remember that `picks` were chosen for it:
    /// for the rest of the turn with `this_turn`, else for as long as it is the same object.
    pub fn remember_modes_chosen(
        &mut self,
        of: &AbilityRef<L, TriggeredAbility>,
        picks: ModePicks,
        this_turn: bool,
    ) -> Result<(), Full> {
        let Some(source) = of.source.filter(|&source| self.permanent(source).is_some()) else {
            return Ok(());
        };
        for mode in picks.iter() {
            let ability = of.ability.number();
            let memo = if this_turn {
                Memo::ModeChosenThisTurn { ability, mode }
            } else {
                Memo::ModeChosen { ability, mode }
            };
            self.remember(source.slot, memo)?;
        }
        Ok(())
    }
}
