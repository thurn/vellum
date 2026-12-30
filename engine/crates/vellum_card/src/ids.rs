//! The identifiers card definitions share with the game state: players' seats, zones, steps
//! and kinds of counter. This crate holds them and the kernel crate depends on it
//!.

use std::fmt;

/// A player's seat at the table, numbered from 0 in turn order: the first decklist's, the
/// second's, and so on, up to [`Seat::MAX`] players. A seat has no "other player": the rules
/// ask the state for a player's opponents, the next player in turn order and the defending
/// players (`vellum_kernel`'s contract, "Players").
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(u8)]
pub enum Seat {
    #[default]
    P0,
    P1,
    P2,
    P3,
    P4,
    P5,
}

impl Seat {
    /// The most players a game may have.
    pub const MAX: usize = 6;

    /// Every seat, in order.
    pub const ALL: [Seat; Seat::MAX] = [Seat::P0, Seat::P1, Seat::P2, Seat::P3, Seat::P4, Seat::P5];

    /// The seat at `index`.
    ///
    /// # Panics
    ///
    /// If `index` is not below [`Seat::MAX`].
    pub const fn new(index: u8) -> Seat {
        match Seat::try_new(index) {
            Some(seat) => seat,
            None => panic!("a seat is 0 to 5"),
        }
    }

    /// The seat at `index`, if there is one.
    pub const fn try_new(index: u8) -> Option<Seat> {
        match index {
            0 => Some(Seat::P0),
            1 => Some(Seat::P1),
            2 => Some(Seat::P2),
            3 => Some(Seat::P3),
            4 => Some(Seat::P4),
            5 => Some(Seat::P5),
            _ => None,
        }
    }

    pub const fn get(self) -> u8 {
        self as u8
    }

    /// The index of this seat's entry in a per-player array.
    pub const fn index(self) -> usize {
        self as usize
    }
}

impl fmt::Display for Seat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.get().fmt(f)
    }
}

/// Where an object is. Objects in [`Zone::Nowhere`] are unused slots.
///
/// [`Zone::Merged`] is no zone of the rules: it is where the game keeps a card that is part of
/// a merged permanent other than the one in the permanent's own slot ([CR 731.2]): "That
/// permanent becomes a merged permanent represented by the card or copy that represented that
/// object in addition to any other components that were representing it." Such a card is on
/// the battlefield as part of that permanent and is in no battlefield list. It comes after
/// [`Zone::Nowhere`], so no [`ZoneSet`] holds it and no ability works there.
///
/// [CR 731.2]: https://yawgatog.com/resources/magic-rules/#R7312
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Zone {
    Library,
    Hand,
    Battlefield,
    Graveyard,
    Exile,
    Stack,
    #[default]
    Nowhere,
    Merged,
    /// The command zone ([CR 408.1]): "a game area reserved for certain specialized objects
    /// that have an overarching effect on the game". Kept after the zones with per-owner
    /// storage, since only a Commander game puts cards there.
    ///
    /// [CR 408.1]: https://yawgatog.com/resources/magic-rules/#R4081
    Command,
    /// No zone ([CR 400.11]): "Outside the game is not a zone." A sideboard card is here, as an object
    /// of its own, only while an effect lets its owner play it from outside the game
    /// ([`crate::Bring::PlayFromOutsideThisTurn`]).
    ///
    /// [CR 400.11]: https://yawgatog.com/resources/magic-rules/#R40011
    Outside,
    /// The ante zone ([CR 400.1]): "Some older cards also use the ante zone." All players
    /// share it, and only a game played for ante puts cards there. No ability works there, so
    /// no [`ZoneSet`] holds it.
    ///
    /// [CR 400.1]: https://yawgatog.com/resources/magic-rules/#R4001
    Ante,
}

impl Zone {
    /// The index of the zone. Only the first [`Self::OWNED`] indices have per-owner storage.
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Zones with a membership bitboard per owner.
    pub const OWNED: usize = 5;

    /// [CR 400.2](https://yawgatog.com/resources/magic-rules/#R4002): "Graveyard, battlefield,
    /// stack, exile, ante, and command are public zones. ... Library and hand are hidden
    /// zones". A card that is part of a merged permanent is on the battlefield. A sideboard card
    /// that may be played is known to all as well, since the decks' lists are.
    pub fn is_public(self) -> bool {
        matches!(
            self,
            Zone::Battlefield
                | Zone::Graveyard
                | Zone::Exile
                | Zone::Stack
                | Zone::Merged
                | Zone::Command
                | Zone::Outside
                | Zone::Ante
        )
    }
}

/// A set of zones: those an ability works in ([CR 113.6]): "Abilities of an instant or sorcery
/// spell usually function only while that object is on the stack. Abilities of all other objects
/// usually function only while that object is on the battlefield."
///
/// [CR 113.6]: https://yawgatog.com/resources/magic-rules/#R1136
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct ZoneSet(u8);

impl ZoneSet {
    pub const NONE: ZoneSet = ZoneSet(0);
    pub const BATTLEFIELD: ZoneSet = ZoneSet::of(Zone::Battlefield);
    pub const STACK: ZoneSet = ZoneSet::of(Zone::Stack);
    pub const LIBRARY: ZoneSet = ZoneSet::of(Zone::Library);
    pub const HAND: ZoneSet = ZoneSet::of(Zone::Hand);
    pub const GRAVEYARD: ZoneSet = ZoneSet::of(Zone::Graveyard);
    pub const EXILE: ZoneSet = ZoneSet::of(Zone::Exile);
    /// Where an eminence ability works ([`crate::Ability::eminence`]).
    pub const COMMAND_OR_BATTLEFIELD: ZoneSet =
        ZoneSet::BATTLEFIELD.union(ZoneSet::of(Zone::Command));
    /// "Anywhere other than your hand": every zone but a hand. A player's cards in another
    /// player's hand are not in "your hand" either, which the rules read of the card's owner.
    pub const OUTSIDE_HAND: ZoneSet = ZoneSet::ALL.without(ZoneSet::HAND);

    /// The zones a set can hold, each at the bit of its position in this list. The mask is a
    /// byte, which `Ability` is sized around, so the list holds at most eight zones. `Nowhere`
    /// is not a zone, and `Merged` is no place an ability functions in (a merged permanent's
    /// cards are all in its one slot), so neither has a bit and a set never contains them. Nor
    /// does `Ante`, where no ability functions.
    const HELD: [Zone; 7] = [
        Zone::Library,
        Zone::Hand,
        Zone::Battlefield,
        Zone::Graveyard,
        Zone::Exile,
        Zone::Stack,
        Zone::Command,
    ];

    /// Every zone an object can be in, the command zone included.
    pub const ALL: ZoneSet = {
        let mut bits = 0;
        let mut i = 0;
        while i < Self::HELD.len() {
            bits |= Self::bit(Self::HELD[i]);
            i += 1;
        }
        ZoneSet(bits)
    };

    /// The zones a card can be put into exile from: every zone but exile itself.
    pub const NOT_EXILE: ZoneSet = ZoneSet::ALL.without(ZoneSet::EXILE);

    /// The set of one zone.
    pub const fn of(zone: Zone) -> ZoneSet {
        ZoneSet(Self::bit(zone))
    }

    /// The bit of one zone: that of its position in [`Self::HELD`]. The match names every
    /// zone, so a new one does not compile until it is either put in the list or given no bit.
    const fn bit(zone: Zone) -> u8 {
        let held = match zone {
            Zone::Nowhere | Zone::Merged | Zone::Outside | Zone::Ante => return 0,
            Zone::Library
            | Zone::Hand
            | Zone::Battlefield
            | Zone::Graveyard
            | Zone::Exile
            | Zone::Stack
            | Zone::Command => zone,
        };
        let mut i = 0;
        while i < Self::HELD.len() {
            if Self::HELD[i] as usize == held as usize {
                return 1 << i;
            }
            i += 1;
        }
        panic!("a zone with a bit is missing from ZoneSet::HELD")
    }

    /// Whether this is [`ZoneSet::ALL`].
    pub const fn holds_all(self) -> bool {
        self.0 == Self::ALL.0
    }

    /// The zones of either set.
    #[must_use]
    pub const fn union(self, other: ZoneSet) -> ZoneSet {
        ZoneSet(self.0 | other.0)
    }

    /// The zones of this set that are not in `other`.
    #[must_use]
    pub const fn without(self, other: ZoneSet) -> ZoneSet {
        ZoneSet(self.0 & !other.0)
    }

    /// Whether a spell cast from `from` was cast from one of these zones. A copy of a card defined
    /// by name is cast from outside the game, which is no zone ([CR 400.11]): "Outside the game is
    /// not a zone." It is still "anywhere other than your hand", so a set of every zone but a hand
    /// that a card can be cast from takes it.
    ///
    /// [CR 400.11]: https://yawgatog.com/resources/magic-rules/#R40011
    #[inline]
    pub const fn takes_cast_from(self, from: Zone) -> bool {
        const ELSEWHERE: ZoneSet = ZoneSet::LIBRARY
            .union(ZoneSet::GRAVEYARD)
            .union(ZoneSet::EXILE)
            .union(ZoneSet::of(Zone::Command));
        self.contains(from)
            || matches!(from, Zone::Nowhere | Zone::Outside)
                && ELSEWHERE.without(self).0 == ZoneSet::NONE.0
    }

    /// Whether `zone` is in the set.
    #[inline]
    pub const fn contains(self, zone: Zone) -> bool {
        self.0 & Self::bit(zone) != 0
    }

    /// Whether every zone of `other` is in the set.
    pub const fn includes(self, other: ZoneSet) -> bool {
        self.0 & other.0 == other.0
    }

    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// Whether this is [`ZoneSet::NOT_EXILE`], which an effect says as no zone at all.
    pub const fn is_all_but_exile(self) -> bool {
        self.0 == Self::NOT_EXILE.0
    }

    /// The zones of the set, in the order of [`Self::HELD`], which is the order [`Zone`] lists
    /// them in.
    pub fn iter(self) -> impl Iterator<Item = Zone> {
        Self::HELD
            .into_iter()
            .filter(move |&zone| self.contains(zone))
    }
}

/// The byte holds every zone of [`ZoneSet::HELD`], each at a bit of its own, and no zone is
/// listed twice.
const _: () = {
    assert!(ZoneSet::HELD.len() <= u8::BITS as usize);
    let mut i = 0;
    while i < ZoneSet::HELD.len() {
        assert!(ZoneSet::bit(ZoneSet::HELD[i]) == 1 << i);
        if i > 0 {
            assert!(ZoneSet::HELD[i - 1] as usize <= ZoneSet::HELD[i] as usize);
        }
        i += 1;
    }
};

/// The steps of a turn ([CR 500.1](https://yawgatog.com/resources/magic-rules/#R5001)): "A
/// turn consists of five phases, in this order: beginning, precombat main, combat, postcombat
/// main, and ending."
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum TurnStep {
    Untap,
    Upkeep,
    Draw,
    PrecombatMain,
    BeginningOfCombat,
    DeclareAttackers,
    DeclareBlockers,
    /// The first of two combat damage steps, which exists only when a creature in combat has
    /// first strike or double strike ([CR 510.4](https://yawgatog.com/resources/magic-rules/#R5104)).
    FirstStrikeDamage,
    CombatDamage,
    EndOfCombat,
    PostcombatMain,
    End,
    Cleanup,
}

impl TurnStep {
    /// The position of this step in [`Self::ALL`].
    pub const fn index(self) -> usize {
        self as usize
    }

    /// Whether this step is of the same phase as `step` and comes before it in the phase (see
    /// CR 500.1).
    pub fn is_in_phase_before(self, step: TurnStep) -> bool {
        self < step && crate::TurnPhase::of(self) == crate::TurnPhase::of(step)
    }

    /// Every step, in turn order.
    pub const ALL: [TurnStep; 13] = [
        TurnStep::Untap,
        TurnStep::Upkeep,
        TurnStep::Draw,
        TurnStep::PrecombatMain,
        TurnStep::BeginningOfCombat,
        TurnStep::DeclareAttackers,
        TurnStep::DeclareBlockers,
        TurnStep::FirstStrikeDamage,
        TurnStep::CombatDamage,
        TurnStep::EndOfCombat,
        TurnStep::PostcombatMain,
        TurnStep::End,
        TurnStep::Cleanup,
    ];
}

/// A set of the steps of a turn, a bit for each, at the step's position in [`TurnStep::ALL`].
/// It has no order of its own: [`Self::steps`] walks it in turn order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct StepSet(u16);

impl StepSet {
    pub const NONE: StepSet = StepSet(0);

    /// The steps `steps` names.
    #[must_use]
    pub const fn of(steps: &[TurnStep]) -> StepSet {
        let mut set = StepSet::NONE;
        let mut i = 0;
        while i < steps.len() {
            set = set.with(steps[i]);
            i += 1;
        }
        set
    }

    /// The bit of `step`. The assertion below the type keeps every step's bit inside the word.
    #[inline]
    const fn bit(step: TurnStep) -> u16 {
        1 << step.index()
    }

    #[inline]
    pub const fn has(self, step: TurnStep) -> bool {
        self.0 & StepSet::bit(step) != 0
    }

    /// The set with `step` in it too.
    #[inline]
    #[must_use]
    pub const fn with(self, step: TurnStep) -> StepSet {
        StepSet(self.0 | StepSet::bit(step))
    }

    /// The set without `step`.
    #[inline]
    #[must_use]
    pub const fn without(self, step: TurnStep) -> StepSet {
        StepSet(self.0 & !StepSet::bit(step))
    }

    #[inline]
    pub const fn is_empty(self) -> bool {
        self.0 == 0
    }

    /// The steps of the set, in turn order.
    pub fn steps(self) -> impl Iterator<Item = TurnStep> + Clone {
        TurnStep::ALL
            .into_iter()
            .filter(move |&step| self.has(step))
    }
}

impl FromIterator<TurnStep> for StepSet {
    fn from_iter<I: IntoIterator<Item = TurnStep>>(steps: I) -> StepSet {
        steps.into_iter().fold(StepSet::NONE, StepSet::with)
    }
}

/// [`TurnStep::ALL`] lists every step at its own index, so [`TurnStep::index`] is a step's
/// position there, and the word holds a bit for each of them.
const _: () = {
    assert!(TurnStep::ALL.len() <= u16::BITS as usize);
    assert!(TurnStep::Cleanup.index() + 1 == TurnStep::ALL.len());
    let mut i = 0;
    while i < TurnStep::ALL.len() {
        assert!(TurnStep::ALL[i].index() == i);
        i += 1;
    }
};

/// A phase that can be added to a turn.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TurnPhase {
    Beginning,
    Main,
    Combat,
    Ending,
}

impl TurnPhase {
    /// The steps to schedule when this kind of phase is added.
    pub const fn steps(self) -> &'static [TurnStep] {
        use TurnStep::{
            BeginningOfCombat, Cleanup, CombatDamage, DeclareAttackers, DeclareBlockers, Draw, End,
            EndOfCombat, FirstStrikeDamage, PostcombatMain, Untap, Upkeep,
        };
        match self {
            Self::Beginning => &[Untap, Upkeep, Draw],
            Self::Main => &[PostcombatMain],
            Self::Combat => &[
                BeginningOfCombat,
                DeclareAttackers,
                DeclareBlockers,
                FirstStrikeDamage,
                CombatDamage,
                EndOfCombat,
            ],
            Self::Ending => &[End, Cleanup],
        }
    }

    /// The kind of phase that contains this step.
    pub const fn of(step: TurnStep) -> Self {
        match step {
            TurnStep::Untap | TurnStep::Upkeep | TurnStep::Draw => Self::Beginning,
            TurnStep::PrecombatMain | TurnStep::PostcombatMain => Self::Main,
            TurnStep::BeginningOfCombat
            | TurnStep::DeclareAttackers
            | TurnStep::DeclareBlockers
            | TurnStep::FirstStrikeDamage
            | TurnStep::CombatDamage
            | TurnStep::EndOfCombat => Self::Combat,
            TurnStep::End | TurnStep::Cleanup => Self::Ending,
        }
    }
}
