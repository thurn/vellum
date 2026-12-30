//! "If a creature with a magnet counter on it attacks, all creatures with magnet counters on them
//! attack if able." ([`vellum_card::Governed::AllAttackIfAnyMatchingDoes`]): a requirement of some of
//! the attacking player's creatures that asks nothing of a declaration with none of them (see
//! [CR 508.1d]): "The active player checks each creature they control to see whether it's affected
//! by any requirements (effects that say a creature attacks if able, or that it attacks if some
//! condition is met)."
//!
//! So which requirements there are depends on the declaration. One that attacks with some of the
//! creatures of a [`Together`] must obey the most requirements that any declaration can, with that
//! one asked of each of them, and one that leaves them all home the most without it. The search asks
//! the same of each [`Scene`], a choice of which of them the finished declaration will have set off,
//! and offers what some scene allows.
//!
//! In a game with no card that says it, [`possible`] is one test.
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

use crate::bitboard::Bitboard;
use crate::card::Types;
use crate::combat::attack_cost;
use crate::continuous::rule_change::makers;
use crate::filter::Evaluate as _;
use crate::ids::SlotId;
use crate::layout::Layout;
use crate::state::{RuleKind, State};
use crate::table::GameTable;
use vellum_card::Governed;
use vellum_kernel::filter::is_for;

/// Some creatures of the active player that must all attack if one of them does.
#[derive(Clone, Copy)]
struct Together<S: SlotId> {
    creatures: Bitboard<S>,
    /// How many permanents say so, each a requirement of its own on each of the creatures.
    permanents: u32,
}

/// Whether some card of the game says it.
#[inline]
pub(super) fn possible(t: &GameTable) -> bool {
    let of_kind = t.rules_of(RuleKind::AllAttackIfAnyDoes);
    !of_kind.is_empty() && some_say(t)
}

#[cold]
#[inline(never)]
fn some_say(t: &GameTable) -> bool {
    (t.rules_of(RuleKind::AllAttackIfAnyDoes).iter())
        .any(|id| matches!(t.rule(id).what, Governed::AllAttackIfAnyMatchingDoes(_)))
}

/// The creatures that must attack together now, each set of them once.
#[cold]
#[inline(never)]
fn sets<L: Layout>(s: &State<L>, t: &GameTable) -> Vec<Together<L::Slot>> {
    let active = s.turn().active();
    let mut sets: Vec<Together<L::Slot>> = Vec::new();
    for (maker, id, you) in makers(s, t, RuleKind::AllAttackIfAnyDoes) {
        let rule = t.rule(id);
        let Governed::AllAttackIfAnyMatchingDoes(filter) = rule.what else {
            continue;
        };
        if !is_for(&rule.players, active, you) {
            continue;
        }
        let words = s.words_of(maker);
        let creatures: Bitboard<L::Slot> = (s.permanents_with_derived())
            .filter(|(slot, d)| {
                d.controller == active
                    && d.types.contains(Types::CREATURE)
                    && filter.matches(s, t, *slot, you, &words)
            })
            .map(|(slot, _)| slot)
            .collect();
        if creatures.is_empty() {
            continue;
        }
        if let Some(same) = sets.iter_mut().find(|set| set.creatures == creatures) {
            same.permanents += 1;
        } else {
            sets.push(Together {
                creatures,
                permanents: 1,
            });
        }
    }
    sets
}

/// How many such requirements the creature in `slot` has now that some creature it must attack
/// together with, or itself, is declared as an attacker.
#[inline]
pub(super) fn count<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u32 {
    if possible(t) {
        count_in_force(s, t, slot)
    } else {
        0
    }
}

#[cold]
#[inline(never)]
fn count_in_force<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u32 {
    let declared = attack_cost::attacking(s);
    (sets(s, t).iter())
        .filter(|set| set.creatures.contains(slot) && !(set.creatures & declared).is_empty())
        .map(|set| set.permanents)
        .sum()
}

/// Which creatures that must attack together the finished declaration has some of. [`Default`] asks
/// nothing more than the attackers already declared do.
#[derive(Clone)]
pub(super) struct Scene<S: SlotId> {
    /// Those that no attacker is declared from yet and that this scene has some of.
    more: Vec<Together<S>>,
    /// Those that already have an attacker declared, whose requirements [`count`] counts.
    begun: Vec<Together<S>>,
    /// The creatures that stay home, because attacking with one would set off what this scene
    /// leaves out.
    out: Bitboard<S>,
    /// The requirements of every creature that an attacker makes ([`super::if_this`]) and that the
    /// state doesn't show, because the declaration is measured from before that attacker.
    each: u32,
}

impl<S: SlotId> Default for Scene<S> {
    fn default() -> Scene<S> {
        Scene {
            more: Vec::new(),
            begun: Vec::new(),
            out: Bitboard::EMPTY,
            each: 0,
        }
    }
}

impl<S: SlotId> Scene<S> {
    /// Whether this asks nothing more than the attackers already declared do.
    pub(super) fn is_plain(&self) -> bool {
        self.more.is_empty() && self.each == 0
    }

    /// Whether a matching requirement applies or could still be set off.
    pub(super) fn has_requirements(&self) -> bool {
        !self.is_plain() || !self.begun.is_empty() || self.leaves_some_out()
    }

    /// Whether the creature in `slot` stays home.
    pub(super) fn leaves_out(&self, slot: S) -> bool {
        self.out.contains(slot)
    }

    /// Whether some creature stays home.
    pub(super) fn leaves_some_out(&self) -> bool {
        !self.out.is_empty()
    }

    /// How many requirements the creature in `slot` has in this scene beside those it has now.
    pub(super) fn more(&self, slot: S) -> u32 {
        (self.more.iter())
            .filter(|set| set.creatures.contains(slot))
            .map(|set| set.permanents)
            .sum::<u32>()
            + self.each
    }

    /// The same requirements with every creature free to attack, as the most that can be obeyed is
    /// counted.
    pub(super) fn with_everyone(&self) -> Scene<S> {
        Scene {
            out: Bitboard::EMPTY,
            ..self.clone()
        }
    }

    /// [`Scene::with_everyone`] of the same declaration before its first attacker, whose attackers
    /// make `each` requirements of every creature.
    pub(super) fn at_the_start(&self, each: u32) -> Scene<S> {
        Scene {
            more: [&self.begun[..], &self.more].concat(),
            begun: Vec::new(),
            out: Bitboard::EMPTY,
            each,
        }
    }
}

/// The declaration before any attacker had taken a place.
pub(super) fn before_attackers<L: Layout>(s: &State<L>, declared: Bitboard<L::Slot>) -> State<L> {
    let mut start = s.clone();
    for &slot in s.battlefield() {
        if declared.contains(slot)
            && let Some(permanent) = s.permanent_at(slot)
        {
            start.remove_from_combat(permanent);
        }
    }
    start
}

/// Each way that the declaration with the attackers `declared` can end up, the one that sets off
/// nothing more first.
#[cold]
#[inline(never)]
pub(super) fn scenes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    declared: Bitboard<L::Slot>,
) -> Vec<Scene<L::Slot>> {
    let (begun, waiting): (Vec<_>, Vec<_>) =
        (sets(s, t).into_iter()).partition(|set| !(set.creatures & declared).is_empty());
    let mut scenes = vec![Scene {
        more: Vec::new(),
        begun,
        out: Bitboard::EMPTY,
        each: 0,
    }];
    for set in waiting {
        let with: Vec<_> = (scenes.iter())
            .map(|scene| {
                let mut scene = scene.clone();
                scene.more.push(set);
                scene
            })
            .collect();
        for scene in &mut scenes {
            scene.out |= set.creatures;
        }
        scenes.extend(with);
    }
    scenes
}
