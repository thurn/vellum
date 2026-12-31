//! The parts of a cost that remove counters or put them: from or on the permanent the cost is
//! on, and from among permanents its player chooses.

use super::{Chosen, Cost, CostAction, CostPart, Measure, Removed, kinds};
use crate::counter::CounterKind;
use crate::filter::Filter;
use crate::ids::Zone;

impl CostPart {
    /// "Remove a [kind] counter from this permanent".
    pub const fn remove(kind: CounterKind) -> CostPart {
        CostPart::This(CostAction::RemoveCounter(Some(kind)))
    }

    /// "Remove `n` [kind] counters from this permanent", for `n` of 2 or more.
    pub const fn remove_n(kind: CounterKind, n: u8) -> CostPart {
        assert!(n >= 2, "one counter is CostPart::remove");
        CostPart::This(CostAction::RemoveCounters(Some(kind), Removed::Exactly(n)))
    }

    /// "Remove X [kind] counters from this permanent" ([`Removed::X`]), as Molten Slagheap's
    /// "{1}, Remove X storage counters from this land". The effect reads the number as
    /// [`crate::Amount::X`].
    pub const fn remove_x(kind: CounterKind) -> CostPart {
        CostPart::This(CostAction::RemoveCounters(Some(kind), Removed::X))
    }

    /// "Remove any number of [kind] counters from this permanent" ([`Removed::AnyNumber`]), as
    /// Fountain of Cho's "Remove any number of storage counters from this land". The effect
    /// reads the number as [`crate::PaidAmount::CountersPaid`].
    pub const fn remove_any_number(kind: CounterKind) -> CostPart {
        CostPart::This(CostAction::RemoveCounters(Some(kind), Removed::AnyNumber))
    }

    /// "Remove all [kind] counters from this permanent" ([`Removed::All`]), as Essence Bottle's
    /// "Remove all elixir counters from this artifact". The effect reads the number as
    /// [`crate::PaidAmount::CountersPaid`].
    pub const fn remove_all(kind: CounterKind) -> CostPart {
        CostPart::This(CostAction::RemoveCounters(Some(kind), Removed::All))
    }

    /// "Remove a [kind] counter from a [filter] you control", as Sunstar Chaplain's "Remove a
    /// +1/+1 counter from a creature you control". Its payer picks which of them it comes from.
    pub const fn remove_counter_from(kind: CounterKind, filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::RemoveCounter(Some(kind)),
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::Count(1),
            },
        )
    }

    /// "Remove a [kind] counter from a permanent you control or suspended card you own", as Rift
    /// Elemental's "Remove a time counter from a permanent you control or suspended card you own".
    /// Its payer picks one of the two sorts. The part's zone is exile, whose cards the player must
    /// own, and a counter removed for a part of that zone may come from a permanent too.
    pub const fn remove_counter_from_permanent_or_suspended(kind: CounterKind) -> CostPart {
        CostPart::Chosen(
            CostAction::RemoveCounter(Some(kind)),
            Chosen {
                zone: Zone::Exile,
                filter: Filter::PERMANENT_OR_SUSPENDED,
                other: false,
                measure: Measure::Count(1),
            },
        )
    }

    /// "Remove `count` [kind] counters from among [filter]s you control", for `count` of 2 or
    /// more, as Iron Spider, Stark Upgrade's "Remove two +1/+1 counters from among artifacts you
    /// control". Each pick of a permanent takes one counter from it, and the same permanent may
    /// be picked again while it has another, so one permanent may supply them all.
    pub const fn remove_counters_among(kind: CounterKind, count: u8, filter: Filter) -> CostPart {
        assert!(count >= 2, "one counter comes from one permanent");
        CostPart::Chosen(
            CostAction::RemoveCounter(Some(kind)),
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::Count(count),
            },
        )
    }

    /// "Remove X [kind] counters from among [filter]s you control", as Light Up the Night's
    /// flashback cost "Remove X loyalty counters from among planeswalkers you control". Each pick
    /// of a permanent takes one counter from it, and the same permanent may be picked again while
    /// it has another, so one permanent may supply them all.
    pub const fn remove_counters_among_x(kind: CounterKind, filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::RemoveCounter(Some(kind)),
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::ExactlyX,
            },
        )
    }

    /// "Remove a counter from a [filter] you control", of any kind, as Falco Spara, Pactweaver's "by
    /// removing a counter from a creature you control". It is picked as
    /// [`CostPart::remove_any_counters_among`] is.
    pub const fn remove_any_counter_from(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::RemoveCounter(None),
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::Count(1),
            },
        )
    }

    /// "Remove `count` counters from among [filter]s you control", of any kinds, for `count` of
    /// 2 or more, as Quilled Greatwurm's "by removing six counters from among creatures you
    /// control". It is picked as [`CostPart::remove_counters_among`] is, and a permanent picked
    /// that has counters of two kinds or more asks which kind leaves it.
    pub const fn remove_any_counters_among(count: u8, filter: Filter) -> CostPart {
        assert!(count >= 2, "one counter comes from one permanent");
        CostPart::Chosen(
            CostAction::RemoveCounter(None),
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::Count(count),
            },
        )
    }

    /// "Remove `count` counters from among other [filter]s you control": as
    /// [`CostPart::remove_any_counters_among`], but never from the permanent the cost is on, as
    /// Tekuthal, Inquiry Dominus's "Remove three counters from among other artifacts, creatures,
    /// and planeswalkers you control".
    pub const fn remove_any_counters_among_others(count: u8, filter: Filter) -> CostPart {
        assert!(count >= 2, "one counter comes from one permanent");
        CostPart::Chosen(
            CostAction::RemoveCounter(None),
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: true,
                measure: Measure::Count(count),
            },
        )
    }

    /// "Remove X counters from a [filter] you control", of any kinds and all from one permanent, X
    /// announced as the ability is activated and none included
    /// ([`CostAction::RemoveCountersFromOne`]). The effect reads the number as [`crate::Amount::X`].
    /// Moxite Refinery.
    pub const fn remove_x_counters_from_one(filter: Filter) -> CostPart {
        CostPart::Chosen(
            CostAction::RemoveCountersFromOne,
            Chosen {
                zone: Zone::Battlefield,
                filter,
                other: false,
                measure: Measure::ExactlyX,
            },
        )
    }

    /// Whether it removes counters from among permanents its player chooses
    /// ([`CostPart::remove_counter_from`], [`CostPart::remove_any_counter_from`],
    /// [`CostPart::remove_counter_from_permanent_or_suspended`],
    /// [`CostPart::remove_counters_among`], [`CostPart::remove_any_counters_among`],
    /// [`CostPart::remove_any_counters_among_others`]), or from one of them
    /// ([`CostPart::remove_x_counters_from_one`]).
    pub const fn removes_counters_among(&self) -> bool {
        matches!(
            self,
            CostPart::Chosen(
                CostAction::RemoveCounter(_) | CostAction::RemoveCountersFromOne,
                _
            )
        )
    }

    /// "Put `n` [kind] counters on this permanent".
    pub const fn put_on_this(kind: CounterKind, n: u8) -> CostPart {
        assert!(n > 0, "a cost of no counters is no part");
        CostPart::This(CostAction::PutCounters(kind, n))
    }

    /// "Remove a counter from this creature": one counter of any kind, as Loch Mare's and
    /// Flitterwing Nuisance's.
    pub const fn remove_any() -> CostPart {
        CostPart::This(CostAction::RemoveCounter(None))
    }

    /// "Remove `n` counters from this creature", of any kinds, for `n` of 2 or more, as Loch
    /// Mare's "Remove two counters from this creature".
    pub const fn remove_any_n(n: u8) -> CostPart {
        assert!(n >= 2, "one counter is CostPart::remove_any");
        CostPart::This(CostAction::RemoveCounters(None, Removed::Exactly(n)))
    }
}

impl Cost {
    /// Whether a part does something to the object the cost is on other than tap, sacrifice or
    /// discard it, as untapping it or putting counters on it does. One bit test, which most costs
    /// fail, before a search of the parts for such an action.
    #[inline]
    pub const fn acts_on_itself_otherwise(&self) -> bool {
        self.kinds & kinds::THIS != 0
    }

    /// The kind and number of the counters it removes from the object it is on, if it
    /// removes a number the card prints. No kind is counters of any kinds. A cost of X, any number
    /// or all of them is [`Cost::removes_counted`].
    #[inline]
    pub fn removes(&self) -> Option<(Option<CounterKind>, u8)> {
        if !self.acts_on_itself_otherwise() {
            return None;
        }
        self.parts.iter().find_map(|part| match part {
            CostPart::This(CostAction::RemoveCounter(kind)) => Some((*kind, 1)),
            CostPart::This(CostAction::RemoveCounters(kind, Removed::Exactly(n))) => {
                Some((*kind, *n))
            }
            CostPart::This(_)
            | CostPart::Chosen(..)
            | CostPart::Loyalty(_)
            | CostPart::LoyaltyX
            | CostPart::Life(_)
            | CostPart::LifeFor(_)
            | CostPart::LifeX
            | CostPart::GenericFor(_)
            | CostPart::ManaForOthersInGraveyard(_)
            | CostPart::ManaForEach(..)
            | CostPart::PayCounters(..)
            | CostPart::PayCountersFor(..)
            | CostPart::PayCountersX(_)
            | CostPart::OneOf(_)
            | CostPart::DiscardHand
            | CostPart::RevealHand
            | CostPart::GetPoison(_)
            | CostPart::StickerKicker
            | CostPart::Mill(_)
            | CostPart::ExileTop(_)
            | CostPart::ExileTopOfGraveyard { .. }
            | CostPart::Choose(_)
            | CostPart::Materials(_)
            | CostPart::DiscardAtRandom(_)
            | CostPart::DiscardAtRandomX
            | CostPart::RollDie(_)
            | CostPart::SpendOnlyOnXColors(_)
            | CostPart::SpendOnlyOnX(_)
            | CostPart::ItsManaCost
            | CostPart::OpponentGainsLife(_)
            | CostPart::EachOtherPlayerGainsLife(_)
            | CostPart::TargetOpponentDraws(_)
            | CostPart::ManaCostOf(_)
            | CostPart::PaidCardManaCost
            | CostPart::GenericMana(_)
            | CostPart::Granter(_)
            | CostPart::UnattachFromSource(_)
            | CostPart::Behold(_)
            | CostPart::BeholdAndExile(_)
            | CostPart::BeholdMany { .. } => None,
        })
    }
}
