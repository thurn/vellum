//! The rules that [`super::Governed::OfPermanents`] changes about some permanents.

use crate::counter::CounterKind;

/// A change to a rule about the permanents that [`super::Governed::OfPermanents`] names, for the
/// player who controls the ability that makes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PermanentRule {
    /// "You may activate abilities of creatures you control as though those creatures had haste.":
    /// the player may pay {T} and {Q} of these creatures ([CR 302.6]): "A creature's activated
    /// ability with the tap symbol or the untap symbol in its activation cost can't be activated
    /// unless the creature has been under its controller's control continuously since their most
    /// recent turn began." The creatures don't have haste, so they can't attack any sooner. Only a
    /// static ability says it, of the creatures a filter accepts. Tyvar, Jubilant Brawler.
    ///
    /// [CR 302.6]: https://yawgatog.com/resources/magic-rules/#R3026
    ActivateAsThoughHasty,
    /// "No more than one creature can attack [this permanent] each combat.": a restriction on the
    /// declaration of attackers ([CR 508.1c]): "The active player checks each creature they control
    /// to see whether it's affected by any restrictions (effects that say a creature can't attack,
    /// or that it can't attack unless some condition is met)." A creature put onto the battlefield
    /// attacking may still attack it (see CR 508.4c). Only a static ability of the planeswalker
    /// says it, of itself. The Eternal Wanderer.
    ///
    /// [CR 508.1c]: https://yawgatog.com/resources/magic-rules/#R5081c
    AttackedByAtMost(u8),
    /// "You may activate loyalty abilities of [this permanent] twice this turn rather than only
    /// once." ([CR 606.3]): "but only if no player has previously activated a loyalty ability of
    /// that permanent that turn." Several of them still allow two. A resolving effect starts it for
    /// the turn (Kaito, Dancing Shadow), or a static ability of the permanent says it of itself,
    /// "twice each turn" (Urza, Planeswalker). Either may say it of the "planeswalkers you
    /// control" that a filter accepts, which are read as an ability would be activated, so one
    /// that enters after an effect began is among them (Urza Assembles the Titans).
    ///
    /// [CR 606.3]: https://yawgatog.com/resources/magic-rules/#R6063
    ActivateLoyaltyTwice,
    /// "[Permanents] can't have [kind] counters put on them." ([CR 122.1], [CR 122.6]): applies
    /// both to counters put on the permanent while on the battlefield and to counters it would be
    /// given as it enters the battlefield. Only a static ability says it, of the permanents a
    /// filter accepts. Blightbeetle.
    ///
    /// [CR 122.1]: https://yawgatog.com/resources/magic-rules/#R1221
    /// [CR 122.6]: https://yawgatog.com/resources/magic-rules/#R1226
    CantGetCounters(CounterKind),
}
