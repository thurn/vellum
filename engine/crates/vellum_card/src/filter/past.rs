//! What a permanent did, or what happened to it, that the game keeps only because a card asks
//! ([`Filter::Past`]).

use super::Filter;

/// One thing a permanent did, or that happened to it, earlier in the turn or the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum PastFact {
    /// [`Filter::DealtDamageByThis`].
    DealtDamageByThis,
    /// [`Filter::DealtDamageToThisThisTurn`].
    DealtDamageToThisThisTurn,
    /// [`Filter::WasBlockedThisTurn`].
    WasBlockedThisTurn,
    /// [`Filter::AttackedDuringYourLastTurn`].
    AttackedDuringYourLastTurn,
    /// [`Filter::AttackedDuringControllersLastTurn`].
    AttackedDuringControllersLastTurn,
    /// [`Filter::TappedToPayForThis`].
    TappedToPayForThis,
    /// [`Filter::BlockedOrBecameBlockedSinceYourLastUpkeep`].
    BlockedOrBecameBlockedSinceYourLastUpkeep,
}

impl PastFact {
    /// Whether it is about the source of the ability that asks, which only a resolution finds.
    pub const fn is_about_this(self) -> bool {
        match self {
            PastFact::DealtDamageByThis
            | PastFact::DealtDamageToThisThisTurn
            | PastFact::TappedToPayForThis => true,
            PastFact::WasBlockedThisTurn
            | PastFact::AttackedDuringYourLastTurn
            | PastFact::AttackedDuringControllersLastTurn
            | PastFact::BlockedOrBecameBlockedSinceYourLastUpkeep => false,
        }
    }
}

#[allow(
    non_upper_case_globals,
    reason = "card files name each as a variant of the filter"
)]
impl Filter {
    /// "[Planeswalker] it has dealt damage to this game": the ability's source, as the object it is
    /// now, dealt this permanent damage, in combat or not and in any turn ([CR 120.1]): "Objects can
    /// deal damage to battles, creatures, planeswalkers, and players." Only planeswalkers remember
    /// it. A source or a planeswalker that left and returned is a new object ([CR 400.7]): "An
    /// object that moves from one zone to another becomes a new object with no memory of, or
    /// relation to, its previous existence." Only a set of objects that a resolution finds reads
    /// it. [`crate::PlayerDamage::ByThis`] says it of a player. The Fallen.
    ///
    /// [CR 120.1]: https://yawgatog.com/resources/magic-rules/#R1201
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    pub const DealtDamageByThis: Filter = Filter::Past(PastFact::DealtDamageByThis);

    /// "[Creature] that dealt damage to this creature this turn": it is still the permanent that
    /// dealt the ability's source damage this turn, in combat or not, also once the source has left
    /// ([CR 608.2h]): "the effect uses the object's last known information." Only a set of objects
    /// that a resolution finds reads it. Giant Albatross.
    ///
    /// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
    pub const DealtDamageToThisThisTurn: Filter = Filter::Past(PastFact::DealtDamageToThisThisTurn);

    /// "Was blocked this turn": it became a blocked creature this turn, because a creature blocked
    /// it or because an effect said so ([CR 509.1h]), whatever became of the blocker and of the
    /// combat. A creature that itself blocked is [`Filter::BlockedThisTurn`]. Fyndhorn Druid.
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    pub const WasBlockedThisTurn: Filter = Filter::Past(PastFact::WasBlockedThisTurn);

    /// "Attacked during your last turn": it was declared as an attacker (see CR 508.4) during the
    /// latest turn of yours that has ended, under your control, as the object it still is. "You" is
    /// its controller. During your turn that is the turn before, and an extra turn is a turn of its
    /// own. Goblin Rock Sled.
    pub const AttackedDuringYourLastTurn: Filter =
        Filter::Past(PastFact::AttackedDuringYourLastTurn);

    /// "[It] attacked during its controller's last turn": [`Filter::AttackedDuringYourLastTurn`] for
    /// the player who controls the permanent now, whoever controls the ability that asks. A creature
    /// that attacked for one player and has changed control since did not attack during its new
    /// controller's last turn. Tangle Kelp.
    pub const AttackedDuringControllersLastTurn: Filter =
        Filter::Past(PastFact::AttackedDuringControllersLastTurn);

    /// "Tapped this turn to pay for its abilities": it was chosen and tapped to pay a cost of an
    /// activated ability of the ability's source ([CR 602.2b]), whatever became of that ability
    /// afterwards, and is still the same object, whoever controls it now. A source that has left is
    /// the object it last was ([CR 603.10a]), and the one that returns is another ([CR 400.7]): "An
    /// object that moves from one zone to another becomes a new object with no memory of, or
    /// relation to, its previous existence." A source that taps itself for {T} is not noted. Only a
    /// set of objects that a resolution finds reads it. Vodalian War Machine.
    ///
    /// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
    /// [CR 602.2b]: https://yawgatog.com/resources/magic-rules/#R6022b
    /// [CR 603.10a]: https://yawgatog.com/resources/magic-rules/#R60310a
    pub const TappedToPayForThis: Filter = Filter::Past(PastFact::TappedToPayForThis);

    /// "Has blocked or been blocked since your last upkeep": it blocked, or it became a blocked
    /// creature, because a creature blocked it or because an effect said so ([CR 509.1h]), since the
    /// last upkeep of "you" began. An attack that nobody blocked is no answer, which
    /// [`Filter::AttackedOrBlockedSinceYourLastUpkeep`] takes for one. A creature that entered since
    /// then counts from its entry. Wiitigo.
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    pub const BlockedOrBecameBlockedSinceYourLastUpkeep: Filter =
        Filter::Past(PastFact::BlockedOrBecameBlockedSinceYourLastUpkeep);
}
