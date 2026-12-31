//! What a permanent does in combat: what it attacks, or what it blocks.
//!
//! Implements: none. Holds the combat role of an object, which the rules crate gives it.

use crate::ids::Seat;
use crate::layout::{Layout, Small};

use super::SlotSet;

/// What an attacking creature attacks (see [CR 506.2]): "that player, planeswalkers they
/// control, and battles they protect may be attacked."
///
/// [CR 506.2]: https://yawgatog.com/resources/magic-rules/#R5062
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum AttackTarget<L: Layout = Small> {
    Player(Seat),
    Planeswalker(L::Slot),
    /// The planeswalker or battle it attacked was removed from combat (see [CR 506.4c]): "It
    /// continues to be an attacking creature, although it is not attacking any player,
    /// planeswalker, or battle."
    ///
    /// [CR 506.4c]: https://yawgatog.com/resources/magic-rules/#R5064c
    Removed,
    /// [`AttackTarget::Removed`] of a planeswalker, with the player who controlled it: a creature
    /// with trample over planeswalkers may still assign its damage to that player, though it
    /// doesn't attack them (see CR 702.19e).
    RemovedPlaneswalker(Seat),
    /// A battle (see [CR 310.5]): "Battles can be attacked." Its defending player is its
    /// protector (see CR 508.5).
    ///
    /// [CR 310.5]: https://yawgatog.com/resources/magic-rules/#R3105
    Battle(L::Slot),
}

impl<L: Layout> AttackTarget<L> {
    /// The planeswalker or battle it names, if it names a permanent.
    #[inline]
    pub fn permanent(self) -> Option<L::Slot> {
        match self {
            AttackTarget::Planeswalker(slot) | AttackTarget::Battle(slot) => Some(slot),
            AttackTarget::Player(_)
            | AttackTarget::Removed
            | AttackTarget::RemovedPlaneswalker(_) => None,
        }
    }

    /// Whether what it attacked was removed from combat, so that it attacks nothing (see CR 506.4c).
    #[inline]
    pub fn is_removed(self) -> bool {
        matches!(
            self,
            AttackTarget::Removed | AttackTarget::RemovedPlaneswalker(_)
        )
    }
}

/// What a permanent is doing in combat (see [CR 506.3]): "Only a creature can attack or
/// block." A creature is attacking, blocking or neither, never both.
///
/// [CR 506.3]: https://yawgatog.com/resources/magic-rules/#R5063
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum CombatRole<L: Layout = Small> {
    #[default]
    None,
    /// An attacking creature (see [CR 508.1k]): "Each chosen creature still controlled by the
    /// active player becomes an attacking creature."
    ///
    /// [CR 508.1k]: https://yawgatog.com/resources/magic-rules/#R5081k
    Attacking {
        target: AttackTarget<L>,
        /// Blocked (see [CR 509.1h]): "An attacking creature with one or more creatures
        /// declared as blockers for it becomes a blocked creature ... A creature remains
        /// blocked even if all the creatures blocking it are removed from combat."
        ///
        /// [CR 509.1h]: https://yawgatog.com/resources/magic-rules/#R5091h
        blocked: bool,
        /// Had first strike or double strike when the first damage step began (see [CR 510.4]).
        ///
        /// [CR 510.4]: https://yawgatog.com/resources/magic-rules/#R5104
        struck_first: bool,
    },
    /// A blocking creature (see [CR 509.1g]): "Each chosen creature still controlled by the
    /// defending player becomes a blocking creature." It blocks no attacker between its
    /// declaration and the choice of what it blocks, and none once those attackers have
    /// left combat (see [CR 506.4]).
    ///
    /// [CR 509.1g]: https://yawgatog.com/resources/magic-rules/#R5091g
    /// [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
    Blocking {
        attackers: SlotSet<L>,
        /// Had first strike or double strike when the first damage step began (see [CR 510.4]).
        ///
        /// [CR 510.4]: https://yawgatog.com/resources/magic-rules/#R5104
        struck_first: bool,
    },
}

impl<L: Layout> Copy for CombatRole<L> where L::BlockList: Copy {}

impl<L: Layout> CombatRole<L> {
    /// An attacking creature that attacks `target`, not yet blocked.
    #[inline]
    pub(crate) fn attacking(target: AttackTarget<L>) -> CombatRole<L> {
        CombatRole::Attacking {
            target,
            blocked: false,
            struck_first: false,
        }
    }

    /// The slots it names: the planeswalker or battle it attacks, or the attackers it blocks.
    #[inline]
    pub(crate) fn names(&self) -> impl Iterator<Item = L::Slot> + '_ {
        let (walker, attackers) = match self {
            CombatRole::Attacking { target, .. } => (target.permanent(), None),
            CombatRole::Blocking { attackers, .. } => (None, Some(attackers.iter())),
            CombatRole::None => (None, None),
        };
        walker.into_iter().chain(attackers.into_iter().flatten())
    }

    /// Stops naming `slot`, which has left combat (see [CR 506.4]): "A planeswalker or battle
    /// that's removed from combat stops being attacked." What attacked it or blocked it
    /// stays in combat, related to nothing. `controller` is who controlled the permanent in
    /// `slot`.
    ///
    /// [CR 506.4]: https://yawgatog.com/resources/magic-rules/#R5064
    #[inline]
    pub(crate) fn forget(&mut self, slot: L::Slot, controller: Seat) {
        match self {
            CombatRole::Attacking { target, .. } if target.permanent() == Some(slot) => {
                *target = if let AttackTarget::Planeswalker(_) = target {
                    AttackTarget::RemovedPlaneswalker(controller)
                } else {
                    AttackTarget::Removed
                };
            }
            CombatRole::Blocking { attackers, .. } => attackers.remove(slot),
            CombatRole::None | CombatRole::Attacking { .. } => {}
        }
    }

    /// The same role with its slots renumbered by `f`.
    #[inline]
    pub(crate) fn map<M: Layout>(&self, f: impl Fn(L::Slot) -> M::Slot) -> CombatRole<M> {
        match self {
            CombatRole::None => CombatRole::None,
            CombatRole::Attacking {
                target,
                blocked,
                struck_first,
            } => CombatRole::Attacking {
                target: match target {
                    AttackTarget::Player(p) => AttackTarget::Player(*p),
                    AttackTarget::Planeswalker(w) => AttackTarget::Planeswalker(f(*w)),
                    AttackTarget::Removed => AttackTarget::Removed,
                    AttackTarget::RemovedPlaneswalker(p) => AttackTarget::RemovedPlaneswalker(*p),
                    AttackTarget::Battle(b) => AttackTarget::Battle(f(*b)),
                },
                blocked: *blocked,
                struck_first: *struck_first,
            },
            CombatRole::Blocking {
                attackers,
                struck_first,
            } => CombatRole::Blocking {
                attackers: attackers.map::<M>(f),
                struck_first: *struck_first,
            },
        }
    }

    /// The role as the bits and the one slot the object's hash has always read, so that
    /// the hash of a game stays what it was before combat had a type of its own: the
    /// rollout and corpus pins in `vellum_bench` hash states.
    #[inline]
    pub(super) fn legacy(&self) -> (u32, Option<L::Slot>) {
        const ATTACKING: u32 = 1 << 2;
        const BLOCKING: u32 = 1 << 8;
        const BLOCKED: u32 = 1 << 9;
        const ATTACKS_PLANESWALKER: u32 = 1 << 10;
        const STRUCK_FIRST: u32 = 1 << 11;
        // Bit 13 is free in the object's hash: attacking a battle sets it beside the bit of a
        // planeswalker, so every other target hashes as it did before battles.
        const ATTACKS_BATTLE: u32 = 1 << 13;
        // Bits 17 to 19 are free too: whose planeswalker it attacked.
        const PLANESWALKER_OF: u32 = 17;
        let first = |on: bool| if on { STRUCK_FIRST } else { 0 };
        match self {
            CombatRole::None => (0, None),
            CombatRole::Attacking {
                target,
                blocked,
                struck_first,
            } => {
                let blocked = if *blocked { BLOCKED } else { 0 };
                let (walker, slot) = match target {
                    AttackTarget::Player(_) => (0, None),
                    AttackTarget::Planeswalker(w) => (ATTACKS_PLANESWALKER, Some(*w)),
                    AttackTarget::Removed => (ATTACKS_PLANESWALKER, None),
                    AttackTarget::RemovedPlaneswalker(p) => (
                        ATTACKS_PLANESWALKER | u32::from(p.get() + 1) << PLANESWALKER_OF,
                        None,
                    ),
                    AttackTarget::Battle(b) => (ATTACKS_PLANESWALKER | ATTACKS_BATTLE, Some(*b)),
                };
                (ATTACKING | blocked | walker | first(*struck_first), slot)
            }
            CombatRole::Blocking {
                attackers,
                struck_first,
            } => (BLOCKING | first(*struck_first), attackers.first()),
        }
    }
}
