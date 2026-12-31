//! The modes chosen for a modal spell or ability on the stack, and those an object remembers
//! were chosen for its triggered or activated ability before.
//!
//! Implements: none. Stores the modes CR 700.2a has chosen, which the rules choose.

use vellum_card::{ModeIx, ModePicks};

use super::{StackEntry, StackItem};
use crate::fixed::Full;
use crate::layout::{Layout, Queue as _};
use crate::memos::Memo;
use crate::object::ObjectRef;
use crate::reference::Permanent;
use crate::state::{AbilityRef, State, TriggeredAbility};
use crate::table::GameTable;

/// The modes chosen for a modal triggered ability on the stack ([`StackEntry::modes`]), a bit
/// each by the mode's printed place. A triggered ability chooses each mode at most once (the
/// card table refuses one that may repeat a mode), so one byte says them all, which fits where
/// a [`ModePicks`] would make every entry larger. The last two bits are no modes, since the card
/// table refuses a triggered ability of seven or more. Each says what happened since an ability was
/// put on the stack: the last whether its source became untapped, and the one before it whether what
/// its effect would last until has happened.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TriggerModes(u8);

const _: () = assert!(ModePicks::MAX_MODES == 8);

impl TriggerModes {
    fn of(picks: ModePicks) -> Self {
        let modes = picks.iter().fold(0, |modes, mode| modes | 1 << mode.get());
        debug_assert_eq!(modes & Self::SINCE, 0, "a triggered ability of seven modes");
        Self(modes)
    }

    /// The modes as picks, in printed order.
    fn picks(self) -> ModePicks {
        (0..Self::UNTIL_HAPPENED_BIT)
            .filter(|mode| self.0 & (1 << mode) != 0)
            .fold(ModePicks::default(), |picks, mode| {
                picks.with(ModeIx::new(mode))
            })
    }

    #[inline]
    pub fn is_empty(self) -> bool {
        self.0 & !Self::SINCE == 0
    }

    const SOURCE_UNTAPPED_BIT: u8 = 7;
    const SOURCE_UNTAPPED: u8 = 1 << Self::SOURCE_UNTAPPED_BIT;
    const UNTIL_HAPPENED_BIT: u8 = 6;
    const UNTIL_HAPPENED: u8 = 1 << Self::UNTIL_HAPPENED_BIT;
    /// The bits that say what happened since the ability was put on the stack.
    const SINCE: u8 = Self::SOURCE_UNTAPPED | Self::UNTIL_HAPPENED;

    /// Whether the ability's source became untapped after the ability was put on the stack
    /// ([`State::note_source_untapped`]), so that nothing it starts "for as long as [the source]
    /// remains tapped" begins (see CR 611.2b). Noted only in a game with
    /// [`crate::Capability::BoundDurations`].
    #[inline]
    pub fn source_untapped(self) -> bool {
        self.0 & Self::SOURCE_UNTAPPED != 0
    }

    pub(super) fn with_source_untapped(self) -> Self {
        Self(self.0 | Self::SOURCE_UNTAPPED)
    }

    /// Whether the event that the ability would phase a permanent out "until" has happened since it was
    /// put on the stack ([`State::note_until_happened`]), so that the permanent doesn't phase out
    /// (see CR 610.4c).
    #[inline]
    pub fn until_happened(self) -> bool {
        self.0 & Self::UNTIL_HAPPENED != 0
    }

    /// The same modes for a copy of the ability, which is put on the stack only now (see CR 707.10).
    #[must_use]
    pub fn without_until_happened(self) -> Self {
        Self(self.0 & !Self::UNTIL_HAPPENED)
    }

    pub(super) fn with_until_happened(self) -> Self {
        Self(self.0 | Self::UNTIL_HAPPENED)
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
                let since = entry.modes.0 & TriggerModes::SINCE;
                entry.modes = TriggerModes(TriggerModes::of(picks).0 | since);
                Ok(())
            }
        }
    }

    /// The modes the source of the triggered or activated ability `of` remembers were chosen for
    /// it, a bit each by the mode's printed place: since the turn began with `this_turn`
    /// ([`Memo::ModeChosenThisTurn`]), else since the source came to be ([`Memo::ModeChosen`]).
    /// A source that has left the battlefield is a new object (see CR 400.7), and its last known
    /// information says which were chosen ([`crate::LastKnown::modes_chosen`]): several triggers
    /// of one ability that waited as it left still choose different modes. None for an ability
    /// with no source.
    pub fn modes_chosen_before(
        &self,
        of: &AbilityRef<L, impl Into<TriggeredAbility> + Copy>,
        this_turn: bool,
    ) -> u8 {
        of.source.map_or(0, |source| {
            self.modes_chosen_of(source, of.ability.into(), this_turn)
        })
    }

    /// [`State::modes_chosen_before`] for the ability `of` of the object `source`, which need not
    /// be on the stack: an activated ability a player might activate.
    pub fn modes_chosen_of(
        &self,
        source: ObjectRef<L>,
        of: TriggeredAbility,
        this_turn: bool,
    ) -> u8 {
        if !self.is_current(source) {
            return self.last_known(source).map_or(0, |row| row.modes_chosen);
        }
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
            if ability == of.number() && lasts_the_turn == this_turn {
                chosen |= 1 << mode.get();
            }
        }
        chosen
    }

    /// Keeps the last-known information of `source`, a permanent about to leave the battlefield,
    /// with the modes chosen for its ability `of`, which waits or is on the stack.
    pub fn keep_modes_chosen(
        &mut self,
        t: &GameTable,
        source: Permanent<L>,
        of: &AbilityRef<L, impl Into<TriggeredAbility> + Copy>,
        this_turn: bool,
    ) -> Result<(), Full> {
        let modes = self.modes_chosen_before(of, this_turn);
        self.record_last_known(t, source)?;
        let source: ObjectRef<L> = source.into();
        if let Some(row) =
            (self.last_known.as_mut_slice().iter_mut()).find(|row| row.object() == source)
        {
            row.modes_chosen = modes;
        }
        Ok(())
    }

    /// Has the source of the triggered or activated ability `of` remember that `picks` were
    /// chosen for it: for the rest of the turn with `this_turn`, else for as long as it is the same object. For
    /// a source that has left the battlefield, its last known information remembers them for as
    /// long as another ability of it waits or is on the stack. A phased-out source is still the
    /// same object, and remembers them itself (see CR 702.26d).
    pub fn remember_modes_chosen(
        &mut self,
        of: &AbilityRef<L, impl Into<TriggeredAbility> + Copy>,
        picks: ModePicks,
        this_turn: bool,
    ) -> Result<(), Full> {
        let Some(source) = of.source else {
            return Ok(());
        };
        if !self.is_current(source) {
            let row =
                (self.last_known.as_mut_slice().iter_mut()).find(|row| row.object() == source);
            if let Some(row) = row {
                row.modes_chosen |= TriggerModes::of(picks).0;
            }
            return Ok(());
        }
        let ability = of.ability.into().number();
        for mode in picks.iter() {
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
