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
}

impl PastFact {
    /// Whether it is about the source of the ability that asks, which only a resolution finds.
    pub const fn is_about_this(self) -> bool {
        match self {
            PastFact::DealtDamageByThis | PastFact::DealtDamageToThisThisTurn => true,
            PastFact::WasBlockedThisTurn | PastFact::AttackedDuringYourLastTurn => false,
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
}
