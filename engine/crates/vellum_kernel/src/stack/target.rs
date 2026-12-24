//! One chosen target of a spell or ability on the stack.
//!
//! Implements: none. Stores a stack entry's targets.

use vellum_card::SpecIx;

use crate::ids::{Seat, SlotId as _};
use crate::layout::{Layout, Small};
use crate::object::ObjectRef;

/// One chosen target: an object, a player or an ability on the stack, and the instance of the
/// word "target" it was chosen for (an index into the ability's target specs).
///
/// Four bytes, where an enum of an [`ObjectRef`], a [`Seat`] and a place beside the spec
/// would take six: `slot` says whether it is an object, and `rest` is what else names it. No
/// field is public, so [`Target::object`], [`Target::player`] and [`Target::ability`] are the
/// only way in and [`Target::as_object`], [`Target::as_player`] and [`Target::as_ability`]
/// the only way out, and `rest` is never read as the wrong one.
///
/// An ability is named by its place on the stack, counted from the bottom, since stack
/// entries have no identity of their own: a field in each entry would be copied in every
/// rollout. An entry put on the stack names only abilities below it, but an effect that
/// changes a target may name one above its own entry (see CR 115.7a), so the names of every
/// entry change when an entry leaves: [`State::take_off_stack`](crate::state::State::take_off_stack) repairs them for one below the
/// top, and [`State::take_top_of_stack`](crate::state::State::take_top_of_stack) makes a name of the top gone.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Target<L: Layout = Small> {
    spec: SpecIx,
    /// The targeted object's slot; none for a player or an ability.
    slot: Option<L::Slot>,
    /// The targeted object's incarnation; the targeted player's seat; or, with
    /// [`Target::ABILITY`] set, the targeted ability's place on the stack, or
    /// [`Target::GONE`] once it has left. Little-endian bytes, so that a target has an
    /// alignment of 1 and a list of them wastes no byte of a [`StackEntry`].
    rest: [u8; 2],
}

const _: () = assert!(size_of::<Target<Small>>() == 4);

/// The fields in order, as a derived `Hash` would; a canonical hash reads an object's
/// incarnation as how long ago it was current ([`crate::repeats`]).
impl<L: Layout> std::hash::Hash for Target<L> {
    fn hash<H: std::hash::Hasher>(&self, h: &mut H) {
        self.spec.hash(h);
        self.slot.hash(h);
        match self.slot {
            Some(slot) => crate::repeats::reference(slot.index(), self.rest()).hash(h),
            None => self.rest().hash(h),
        }
    }
}

/// What an ability target names: its entry's place on the stack, counted from the bottom, or
/// nothing, once that entry has left the stack.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AbilityTarget {
    At(usize),
    /// The ability has left the stack, which makes it an illegal target
    /// (see [CR 608.2b]): "A target that's no longer in the zone it was in when it was targeted
    /// is illegal."
    ///
    /// [CR 608.2b]: https://yawgatog.com/resources/magic-rules/#R6082b
    Gone,
}

impl<L: Layout> Target<L> {
    /// The bit of `rest` that marks an ability.
    const ABILITY: u16 = 0x8000;
    /// `rest` for an ability that has left the stack.
    const GONE: u16 = u16::MAX;

    #[inline]
    fn rest(self) -> u16 {
        u16::from_le_bytes(self.rest)
    }

    #[inline]
    pub fn object(spec: SpecIx, object: ObjectRef<L>) -> Target<L> {
        Target {
            spec,
            slot: Some(object.slot),
            rest: object.incarnation.to_le_bytes(),
        }
    }

    #[inline]
    pub fn player(spec: SpecIx, player: Seat) -> Target<L> {
        Target {
            spec,
            slot: None,
            rest: u16::from(player.get()).to_le_bytes(),
        }
    }

    /// The activated or triggered ability at `place` on the stack, counted from the bottom.
    #[inline]
    pub fn ability(spec: SpecIx, place: usize) -> Target<L> {
        let place = u16::try_from(place).expect("a stack place fits in 15 bits");
        assert!(place < Self::GONE & !Self::ABILITY, "a stack place fits");
        Target {
            spec,
            slot: None,
            rest: (Self::ABILITY | place).to_le_bytes(),
        }
    }

    /// Set in `spec` of a target that records its opponent ([`Target::for_opponent`]): the
    /// low four bits are then the instance of "target", and the three above them the seat.
    const OPPONENT: u8 = 0x80;

    /// The instance of the word "target" it was chosen for.
    #[inline]
    pub fn spec(self) -> SpecIx {
        let raw = self.spec.get();
        if raw & Self::OPPONENT == 0 {
            self.spec
        } else {
            SpecIx::new(raw & 0x0f)
        }
    }

    /// The same target, recording that it was chosen among the permanents `opponent`
    /// controlled, as "for each opponent, ... target ... that opponent controls" chooses it
    /// (see [CR 601.2c]). An instance of "target" past the fifteenth records nothing.
    ///
    /// [CR 601.2c]: https://yawgatog.com/resources/magic-rules/#R6012c
    #[inline]
    #[must_use]
    pub fn for_opponent(self, opponent: Seat) -> Self {
        let spec = self.spec().get();
        if spec > 0x0f {
            return self;
        }
        Self {
            spec: SpecIx::new(Self::OPPONENT | (opponent.get() << 4) | spec),
            ..self
        }
    }

    /// The opponent [`Target::for_opponent`] recorded.
    #[inline]
    pub fn chosen_for(self) -> Option<Seat> {
        let raw = self.spec.get();
        (raw & Self::OPPONENT != 0)
            .then(|| Seat::try_new((raw >> 4) & 0x07))
            .flatten()
    }

    /// The same target numbered in the target list of one mode.
    #[must_use]
    pub fn with_spec(self, spec: SpecIx) -> Self {
        let renumbered = Self { spec, ..self };
        match self.chosen_for() {
            Some(opponent) => renumbered.for_opponent(opponent),
            None => renumbered,
        }
    }

    /// Whether `other` is the same object, player or ability, whichever instance of "target"
    /// each was chosen for.
    #[inline]
    pub fn same_choice(self, other: Self) -> bool {
        self.slot == other.slot && self.rest == other.rest
    }

    /// The targeted object, if it is one.
    #[inline]
    pub fn as_object(self) -> Option<ObjectRef<L>> {
        self.slot.map(|slot| ObjectRef {
            slot,
            incarnation: self.rest(),
        })
    }

    /// The targeted player, if it is one.
    #[inline]
    pub fn as_player(self) -> Option<Seat> {
        if self.slot.is_some() {
            return None;
        }
        // Ability targets pack a high bit into this field. Only a bare seat index names a seat.
        u8::try_from(self.rest()).ok().and_then(Seat::try_new)
    }

    /// The targeted ability, if it is one.
    #[inline]
    pub fn as_ability(self) -> Option<AbilityTarget> {
        match self.slot {
            None if self.rest() == Self::GONE => Some(AbilityTarget::Gone),
            None if self.rest() & Self::ABILITY != 0 => {
                Some(AbilityTarget::At(usize::from(self.rest() & !Self::ABILITY)))
            }
            _ => None,
        }
    }

    /// The same target after the entry at `removed` left the stack: one
    /// that named it is gone, one that named a higher place names the place one lower, and
    /// any other is unchanged.
    #[inline]
    #[must_use]
    pub(crate) fn after_removal(self, removed: usize) -> Target<L> {
        match self.as_ability() {
            Some(AbilityTarget::At(place)) if place == removed => Target {
                rest: Self::GONE.to_le_bytes(),
                ..self
            },
            Some(AbilityTarget::At(place)) if place > removed => {
                Target::ability(self.spec, place - 1)
            }
            Some(AbilityTarget::At(_) | AbilityTarget::Gone) | None => self,
        }
    }

    /// The same target in another layout: an ability's place and a player's seat are the
    /// same in every layout.
    #[inline]
    pub(crate) fn with_slot<M: Layout>(self, slot: Option<M::Slot>) -> Target<M> {
        Target {
            spec: self.spec,
            slot,
            rest: self.rest,
        }
    }
}
