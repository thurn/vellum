//! Keeps the controller and facts about the source of a stacked or delayed ability.
//!
//! Implements: none. Stores information about an ability's source for the rules.

use vellum_card::CastingKinds;

use crate::ids::{Seat, SlotId};
use crate::layout::{Layout, Queue, Small, index};
use crate::reference::Permanent;
use crate::relayout::Relayout;
use crate::state::{ObjectRef, StackEntry, StackItem, State};
use crate::table::GameTable;

/// An ability's controller, whether its source has transformed, and the costs paid if it
/// triggered on its own cast. The seat occupies the low bits: one in [`crate::Small`], whose
/// two seats make the value the byte it has always been, and three in [`crate::Large`], for
/// six seats. The seven bits above the seat hold zero when neither record is present,
/// `TRANSFORMED_CODE` when a permanent's ability saw its source transform, `ENTERING_CODE` or
/// `OWN_ENTRY_CODE` for an ability that waits after a permanent entering made it trigger, or the packed
/// casting kinds plus one for a cast trigger (whose source is a spell on the stack and never
/// transforms), or `DEFENDING_CODE` plus how far round the table its defending player sits, for
/// an activated ability that keeps one, or a copy of it. Without any record, the value is the seat discriminant.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct AbilityController<L: Layout = Small>(L::Index);

// The code of every first byte of casting kinds a cast trigger can store stays below the
// codes of the other records.
const _: () = assert!(
    (CastingKinds::MOST_PACKED_WITHOUT_REPLICATE as usize) + 1
        < AbilityController::<Small>::DEFENDING_CODE
);

/// Which permanent entering made an ability trigger.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entrant {
    /// Only permanents other than the ability's source.
    Other,
    /// The ability's own source, alone or among others.
    Source,
}

impl<L: Layout> AbilityController<L> {
    /// How many low bits name the seat: enough for every seat of the layout.
    const SEAT_BITS: u32 = L::Slot::PLAYERS.next_power_of_two().trailing_zeros();
    const SEAT_MASK: usize = (1 << Self::SEAT_BITS) - 1;
    const TRANSFORMED_CODE: usize = 0x7f;
    const ENTERING_CODE: usize = 0x7e;
    /// The first of one code for each seat but the controller's, up to the codes above.
    const DEFENDING_CODE: usize = Self::ENTERING_CODE - (Seat::ALL.len() - 1);
    /// The same code as a defending player's, which no spare code is left beside: only an activated
    /// ability on the stack has that one, and only a triggered ability about to be queued has this.
    const OWN_ENTRY_CODE: usize = Self::DEFENDING_CODE;
    /// A waiting trigger raised by an unfinished spell or ability, dropped if it is taken back.
    /// Shares a code with a defending player, which only an activated ability on the stack holds,
    /// and is cleared before the trigger can go on the stack.
    const DURING_CAST_CODE: usize = Self::DEFENDING_CODE + 1;

    #[inline]
    fn bits(self) -> usize {
        self.0.into()
    }

    #[inline]
    fn code(self) -> usize {
        self.bits() >> Self::SEAT_BITS
    }

    #[inline]
    fn with_code(self, code: usize) -> Self {
        Self(index::<L>(
            (self.bits() & Self::SEAT_MASK) | (code << Self::SEAT_BITS),
        ))
    }

    #[inline]
    pub fn seat(self) -> Seat {
        Seat::ALL[self.bits() & Self::SEAT_MASK]
    }

    /// Remembers the paid costs of the spell this ability triggered on, its own source: the
    /// first byte of its casting kinds ([`CastingKinds::packed`]). Replicate is recorded in the
    /// trigger's information instead.
    #[must_use]
    pub fn with_cast_costs(self, paid: CastingKinds) -> Self {
        debug_assert!(!self.source_has_transformed());
        let code = usize::from(paid.without_replicate().packed()) + 1;
        assert!(code < Self::DEFENDING_CODE);
        self.with_code(code)
    }

    /// The costs of the cast that created this trigger, still available if the spell leaves.
    pub fn cast_costs(self) -> Option<CastingKinds> {
        let code = self.code();
        if code == 0 || code >= Self::DEFENDING_CODE {
            None
        } else {
            u8::try_from(code - 1).ok().map(CastingKinds::from_packed)
        }
    }

    /// Remembers the defending player of an attacking permanent as its ability is activated,
    /// whose permanents the ability targets (see CR 508.5): it still names that player once the
    /// permanent has left combat. A controller who defends, as only an ability any player may
    /// activate, or a copy of another player's ability, could be, is not recorded. A source that
    /// transforms afterward overwrites the record,
    /// and is still attacking whom it did.
    #[must_use]
    pub fn with_defender(self, defender: Seat) -> Self {
        debug_assert_eq!(self.code(), 0, "an ability with another record");
        let seats = Seat::ALL.len();
        let after = (defender.index() + seats - self.seat().index()) % seats;
        match after {
            0 => self,
            after => self.with_code(Self::DEFENDING_CODE + after - 1),
        }
    }

    /// Makes this the controller of a copy of its activated ability that `copier` controls,
    /// which keeps the defending player its targets are read of (see CR 707.10).
    pub fn hand_to_copier(&mut self, copier: Seat) {
        let defender = self.defender();
        *self = Self::from(copier);
        if let Some(defender) = defender {
            *self = self.with_defender(defender);
        }
    }

    /// The defending player the ability keeps ([`AbilityController::with_defender`]).
    pub fn defender(self) -> Option<Seat> {
        let code = self.code();
        (Self::DEFENDING_CODE..Self::ENTERING_CODE)
            .contains(&code)
            .then(|| {
                let after = code - Self::DEFENDING_CODE + 1;
                Seat::ALL[(self.seat().index() + after) % Seat::ALL.len()]
            })
    }

    /// Remembers that a permanent entering the battlefield made this ability trigger, and which
    /// one it was, until
    /// [`AbilityController::take_entering`] reads it as the ability is queued. Written
    /// only in a game with [`crate::Capability::AbilityTriggers`], and never for a delayed
    /// ability, which may hold that its source has transformed.
    pub fn note_entering(&mut self, entrant: Entrant) {
        debug_assert_eq!(self.code(), 0, "an ability with another record");
        *self = self.with_code(match entrant {
            Entrant::Other => Self::ENTERING_CODE,
            Entrant::Source => Self::OWN_ENTRY_CODE,
        });
    }

    /// Which permanent entering made this ability trigger, if one did, which it then forgets
    /// ([`AbilityController::note_entering`]).
    #[must_use]
    pub fn take_entering(&mut self) -> Option<Entrant> {
        let entrant = match self.code() {
            Self::ENTERING_CODE => Entrant::Other,
            Self::OWN_ENTRY_CODE => Entrant::Source,
            _ => return None,
        };
        *self = self.with_code(0);
        Some(entrant)
    }

    /// Marks a queued waiting trigger as raised by the unfinished spell or ability on top of the
    /// stack, so taking that cast or ability back drops it.
    pub(crate) fn mark_during_cast(&mut self) {
        debug_assert_eq!(self.code(), 0, "a trigger with another record");
        *self = self.with_code(Self::DURING_CAST_CODE);
    }

    /// Whether this waiting trigger was raised by the unfinished spell or ability on top of the
    /// stack ([`AbilityController::mark_during_cast`]).
    #[inline]
    pub(crate) fn is_during_cast(self) -> bool {
        self.code() == Self::DURING_CAST_CODE
    }

    /// Clears the unfinished-cast mark once the spell or ability finishes.
    #[inline]
    pub(crate) fn clear_during_cast(&mut self) {
        if self.is_during_cast() {
            *self = self.with_code(0);
        }
    }

    fn mark_transformed(&mut self) {
        debug_assert!(self.cast_costs().is_none());
        *self = self.with_code(Self::TRANSFORMED_CODE);
    }

    fn source_has_transformed(self) -> bool {
        self.code() == Self::TRANSFORMED_CODE
    }
}

impl<L: Layout> From<Seat> for AbilityController<L> {
    #[inline]
    fn from(seat: Seat) -> Self {
        Self(index::<L>(seat.index()))
    }
}

/// The same seat and record, with the seat in as many bits as layout `M` gives it.
impl<L: Layout> Relayout for AbilityController<L> {
    type In<M: Layout> = AbilityController<M>;

    fn relayout<M: Layout>(&self) -> AbilityController<M> {
        AbilityController::<M>::from(self.seat()).with_code(self.code())
    }
}

impl<L: Layout> StackEntry<L> {
    /// Whether its source has transformed since this ability started waiting
    /// (see CR 701.27g).
    pub fn source_has_transformed(&self) -> bool {
        match self.item {
            StackItem::Activated { of, .. } => of.controller.source_has_transformed(),
            StackItem::Triggered { of, .. } => of.controller.source_has_transformed(),
            StackItem::Spell { .. } => false,
        }
    }

    /// Records that this ability's source has transformed (see CR 701.27g).
    pub fn mark_source_transformed(&mut self) {
        match &mut self.item {
            StackItem::Activated { of, .. } => of.controller.mark_transformed(),
            StackItem::Triggered { of, .. } => of.controller.mark_transformed(),
            StackItem::Spell { .. } => {}
        }
    }
}

impl<L: Layout> State<L> {
    /// Records a transform for the abilities already waiting on the same permanent.
    /// See [CR 701.27g]: "the permanent does so only if it hasn’t transformed or converted
    /// since the ability was put onto the stack." A delayed ability counts from creation.
    ///
    /// [CR 701.27g]: https://yawgatog.com/resources/magic-rules/#R70127g
    pub(crate) fn mark_source_transformed(&mut self, t: &GameTable, permanent: Permanent<L>) {
        let source = Some(ObjectRef::from(permanent));
        for entry in self.stack.as_mut_slice() {
            if entry.source() == source {
                entry.mark_source_transformed();
            }
        }
        for trigger in self.delayed.as_mut_slice() {
            if trigger.of.source == source {
                trigger.of.controller.mark_transformed();
            }
        }
        for trigger in self.triggers.as_mut_slice() {
            let of = trigger.of;
            if of.source == source
                && of
                    .ability
                    .of_face(t.def(of.card).face(of.face))
                    .trigger()
                    .is_some_and(|trigger| trigger.delayed)
            {
                trigger.of.controller.mark_transformed();
            }
        }
    }
}
