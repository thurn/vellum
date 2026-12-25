//! [`PickLimit`]: how many of the objects it names a choice of several takes, and what they may add
//! up to.

use crate::filter::Stat;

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
    /// from a graveyard. Only an object that still fits beside those picked is offered, and with
    /// none left that does the choice ends. An {X} in the mana cost of a card in a graveyard is 0
    /// ([CR 202.3e]): "When calculating the mana value of an object with an {X} in its mana cost, X
    /// is treated as 0 while the object is not on the stack". For targets the same words are
    /// [`crate::TargetSpec::total_at_most`].
    ///
    /// [CR 202.3e]: https://yawgatog.com/resources/magic-rules/#R2023e
    UpToTotal(Stat, u8),
    /// Up to one object for each kind of the [`crate::Filter::AnyOf`] that the set chosen from is
    /// narrowed by ([`crate::Objects::Matching`]), none included: "a Saga card and/or a land card
    /// from among them". Only an object that leaves each one picked a kind of its own is offered,
    /// as the player makes the choices while the effect applies (see [CR 608.2d]), so one that is
    /// of two kinds fills either place.
    ///
    /// [CR 608.2d]: https://yawgatog.com/resources/magic-rules/#R6082d
    OneOfEach,
}

impl PickLimit {
    /// Whether the player may pick fewer than the count, and none.
    pub const fn is_up_to(self) -> bool {
        !matches!(self, PickLimit::Exactly)
    }
}
