//! [`PickLimit`]: how many of the objects it names a choice of several takes, and what they may add
//! up to.

use crate::filter::Stat;
use crate::{Amount, Quality};

/// How many objects a player picks for [`crate::Effect::ChooseCards`], beside its count. A player
/// picks them one at a time as the instruction is followed ([CR 608.2d]): "the player announces
/// these while applying the effect."
///
/// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PickLimit {
    /// Exactly the count, as Doomsday searches for five cards. A player who has fewer to pick from
    /// takes them all (see CR 609.3).
    Exactly,
    /// Any number up to the count, none included: "any number of other creatures", "up to X land
    /// cards from your hand".
    UpTo,
    /// Any number up to the count, none included, whose numbers of one kind add up to no more than
    /// this: "up to two creature cards with total mana value 4 or less", as Lively Dirge returns
    /// from a graveyard. The total is settled once, as the choice begins, so it may be one that
    /// the resolution just made, such as the sum of two dice. Only an object that still fits beside those picked is offered, and with
    /// none left that does the choice ends. An {X} in the mana cost of a card in a graveyard is 0
    /// ([CR 202.3e]): "When calculating the mana value of an object with an {X} in its mana cost, X
    /// is treated as 0 while the object is not on the stack". For targets the same words are
    /// [`crate::TargetSpec::total_at_most`].
    ///
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    UpToTotal(Stat, &'static Amount),
    /// Up to one object for each kind of the [`crate::Filter::AnyOf`] that the set chosen from is
    /// narrowed by ([`crate::Objects::Matching`]), none included: "a Saga card and/or a land card
    /// from among them". Only an object that leaves each one picked a kind of its own is offered,
    /// as the player makes the choices while the effect applies (see [CR 608.2d]), so one that is
    /// of two kinds fills either place.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    OneOfEach,
    /// Any number up to the count, none included, that all have different names: "any number of
    /// artifact tokens and/or creature tokens you control with different names". Only an object
    /// that differs in name from each one picked is offered, and an object with no name, such as a
    /// face-down permanent, never is ([CR 201.2b]): "Those objects have different names only if
    /// each of them has at least one name and no two objects in that group have a name in common."
    /// One object alone is no group whose names could be the same, and yet with no name it has no
    /// name that differs. For targets the same words are [`crate::TargetSpec::different`].
    ///
    /// [CR 201.2b]: https://yawgatog.com/resources/magic-rules/#R2012b
    DifferentNames,
    /// One remaining object for each kind of the set's [`crate::Filter::AnyOf`], in filter
    /// order. A kind with no remaining candidate is skipped.
    OneOfEachInOrder,
    /// Any number up to the count, none included, whose values of this quality are pairwise
    /// distinct: "any number of cards with different mana values". Only an object that differs in
    /// that quality from each one picked is offered (and for [`Quality::Name`], only a named one,
    /// see CR 201.2b). For targets the same words are [`crate::TargetSpec::different`].
    Distinct(Quality),
    /// One card for each kind of the set's [`crate::Filter::AnyOf`], as many as can be filled
    /// at once and no card for two: "return a creature card and a land card from your
    /// graveyard", as Sudden Reclamation says. A card of two kinds fills only one of them
    /// (see [CR 609.3]): "it does only as much as possible."
    ///
    /// [CR 609.3]: https://yawgatog.com/resources/magic-rules/#R6093
    MostOfEach,
    /// One object for each different value of this quality among the set, whatever the count:
    /// "for each different power among creatures on the battlefield, choose a creature with that
    /// power". A player may choose none of no value: each pick offers only the objects whose
    /// value no picked one has, and the choice ends when every value has one
    /// (see [CR 608.2d]). Signed values differ as they are, so a power of -1 is its own. An
    /// object that alone has its value is taken unasked.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    OnePerValue(Quality),
    /// Any number up to the count, none included, and no more than the player can pay this mana
    /// for each of, in all: "may choose any number of tapped nongreen creatures they control and
    /// pay {2} for each creature chosen this way". The next instruction asks for the payment.
    Payable(&'static crate::ManaCost),
}

impl PickLimit {
    /// Whether this is [`PickLimit::Distinct`] or [`PickLimit::OnePerValue`] by a quality an object may have several values
    /// of, which a choice can't compare.
    pub(crate) const fn many_valued(self) -> bool {
        if let PickLimit::Distinct(quality) | PickLimit::OnePerValue(quality) = self {
            !matches!(
                quality,
                Quality::Name | Quality::Power | Quality::ManaValue | Quality::Controller
            )
        } else {
            false
        }
    }

    /// Whether the player may pick fewer than the count, and none.
    pub const fn is_up_to(self) -> bool {
        !matches!(
            self,
            PickLimit::Exactly
                | PickLimit::OneOfEachInOrder
                | PickLimit::MostOfEach
                | PickLimit::OnePerValue(_)
        )
    }
}
