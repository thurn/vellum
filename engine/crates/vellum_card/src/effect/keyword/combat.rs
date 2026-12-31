//! [`CombatEffect`]: the instructions that change which creatures attack or block, or that end the
//! combat phase, reached through [`KeywordEffect::Combat`].

#[cfg(doc)]
use crate::effect::KeywordEffect;
use crate::effect::{Objects, Players};

/// An instruction that changes a combat already under way (CR 506.4, CR 508, CR 509), or how many
/// combats a turn has.
#[derive(Clone, Copy, Debug)]
pub enum CombatEffect {
    /// "Remove [objects] from combat" ([CR 506.4]): "A creature that’s removed from combat stops
    /// being an attacking, blocking, blocked, and/or unblocked creature." It deals no combat
    /// damage from then on, and what blocked it stays blocking. It stays tapped or untapped
    /// ([CR 506.4b]). Reconnaissance.
    ///
    /// [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
    /// [CR 506.4b]: https://yawgatog.com/resources/magic-rules/#R5064b
    RemoveFromCombat(Objects),
    /// "Remove [a blocking creature] from combat, and creatures it was blocking that had become
    /// blocked by only that creature this combat become unblocked." A removed blocker would
    /// otherwise leave them blocked ([CR 509.1h]): "A creature remains blocked even if all the
    /// creatures blocking it are removed from combat." One that isn't blocking is only removed.
    /// Imprison.
    ///
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    RemoveFromCombatUnblocking(Objects),
    /// "If each of those creatures could block all creatures that the other is blocking, remove both
    /// of them from combat. Each one then blocks all creatures the other was blocking." Of exactly
    /// two blocking creatures; of any other number nothing happens. Being tapped, evasion,
    /// protection and the number of creatures one may block count, and costs to block don't. The
    /// attackers stay blocked, and the two block anew: abilities that trigger as they block, or as
    /// a creature blocks an attacker, trigger again (see [CR 509.3a], see [CR 509.3d]), and those of
    /// "becomes blocked" don't (see [CR 509.3c]). One whose counterpart's attackers have all left
    /// combat blocks nothing and is only removed. Sorrow's Path.
    ///
    /// [CR 509.3a]: https://yawgatog.com/resources/magic-rules/#R5093a
    /// [CR 509.3c]: https://yawgatog.com/resources/magic-rules/#R5093c
    /// [CR 509.3d]: https://yawgatog.com/resources/magic-rules/#R5093d
    SwapWhatTheyBlock(Objects),
    /// Remove a blocking creature from combat, unblocking attackers no other creature blocked
    /// this combat, then have it block an attacking creature of your choice (see CR 509.1h, 509.3c).
    MoveBlocker { blocker: Objects },
    /// "Remove [a creature] from combat. Creatures it was blocking that had become blocked by only
    /// that creature this combat become unblocked. You may have it block an attacking creature of
    /// your choice." [`CombatEffect::MoveBlocker`] with the new block optional. False Orders.
    MayMoveBlocker { blocker: Objects },
    /// "Choose a player or planeswalker [with] is attacking. [Objects] is attacking that player or
    /// planeswalker": it never attacked, so nothing triggers on it (see CR 508.4). Tahngarth.
    BecomeAttacking { objects: Objects, with: Players },
    /// Of two blocked attacking creatures: "If each of those creatures could be blocked by all
    /// creatures that the other is blocked by, each creature that's blocking exactly one of those
    /// attacking creatures stops blocking it and is blocking the other attacking creature." The
    /// restrictions that a declaration checks ([CR 509.1b]) say what could be blocked, and if any
    /// of them forbids one of the new blocks nothing moves. Both creatures stay blocked, even one
    /// that nothing blocks any more ([CR 509.1h]), and nothing "blocks" or "becomes blocked" again.
    /// Without two such creatures, as when a target has become illegal, it does nothing. General
    /// Jarkeld.
    ///
    /// [CR 509.1b]: https://yawgatog.com/resources/magic-rules/#R5091b
    /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
    ExchangeBlockers(Objects),
    /// "End the combat phase" ([CR 725.2]): exile every spell and ability on the stack, this one
    /// too, remove all creatures from combat and go straight to the next phase, so nothing after
    /// it happens and no "at end of combat" ability triggers. Outside a combat phase it does
    /// nothing ([CR 725.2g]). Merciful Mandate.
    ///
    /// [CR 725.2]: https://yawgatog.com/resources/magic-rules/#R7252
    /// [CR 725.2g]: https://yawgatog.com/resources/magic-rules/#R7252g
    EndCombatPhase,
    /// "Reselect which player or permanent [attackers] is attacking", one by one (see CR 508.7),
    /// or "you may reselect" if `optional`. Tuvok, Chief Tactical Officer.
    ReselectAttackTarget { attackers: Objects, optional: bool },
    /// "You may reselect which player [attackers] is attacking": among its controller's
    /// opponents, never a planeswalker or a battle (see CR 508.7). Capricopian.
    ReselectAttackedPlayer(Objects),
    /// "[attackers] are now attacking [player]", with no choice and no new declaration (see CR
    /// 508.7). One whose controller can't attack that player keeps what it attacks. Portal
    /// Manipulator.
    MoveAttackers { attackers: Objects, player: Players },
    /// "If you gain control of a creature this way, tap it, and it's attacking that player": the
    /// instruction after the one that has the ability's controller gain control of `creatures`. One
    /// they don't control now is not affected. One they do is tapped, and attacks `player`
    /// themselves, never a planeswalker of theirs ([CR 508.4]): "if an effect states that a creature
    /// is attacking, its controller chooses which defending player ... it's attacking (unless the
    /// effect has already specified). Such creatures are “attacking” but, for the purposes of
    /// trigger events and effects, they never “attacked.”" Defender, summoning sickness and costs
    /// to attack don't matter ([CR 508.4c]). `player` controlled the creatures until
    /// then, so when that is the ability's controller, as of a copy, nothing is gained or tapped. The
    /// outcome is the creatures gained. Midnight Crusader Shuttle.
    ///
    /// [CR 508.4]: https://yawgatog.com/resources/magic-rules/#R5084
    /// [CR 508.4c]: https://yawgatog.com/resources/magic-rules/#R5084c
    AttackAfterControl { creatures: Objects, player: Players },
    /// "After the first combat phase this turn, there's [phases]" ([CR 500.8]): whosever turn it is,
    /// and nothing once that phase has ended or if the turn has none. "At the beginning of that
    /// combat" is the first combat added ([`crate::Trigger::beginning_of_that_combat`]). Swinging
    /// Ship.
    ///
    /// [CR 500.8]: https://yawgatog.com/resources/magic-rules/#R5008
    PhasesAfterFirst(&'static [crate::TurnPhase]),
}
