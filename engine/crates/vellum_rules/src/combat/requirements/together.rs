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
//! Where teams share their turns, "If a creature an opponent controls attacks, all creatures that
//! opponent controls attack if able." and the two other requirements that some attacker sets off
//! ([`super::toll`]) are about one player's creatures too: a teammate's attack sets off none of
//! them. They are then sets of the same kind, whose creatures and whose causes may differ
//! ([`sets_of_each_player`]).
//!
//! In a game with no card that says it, [`possible`] is one test.
//!
//! [CR 508.1d]: https://yawgatog.com/resources/magic-rules/#R5081d
//!
//! Implements: none. Counts the requirements of the declaration of attackers (CR 508.1).

use super::{if_others, if_this};
use crate::bitboard::Bitboard;
use crate::card::Types;
use crate::combat::attack_cost;
use crate::continuous::rule_change::makers;
use crate::filter::Evaluate as _;
use crate::fixed::Full;
use crate::ids::{Seat, SlotId};
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{RuleKind, State};
use crate::table::GameTable;
use vellum_card::Governed;

/// Some creatures of the active player, or of their team, that must all attack if one of `causes` does.
#[derive(Clone, Copy)]
struct Together<S: SlotId> {
    creatures: Bitboard<S>,
    /// The creatures any of which sets it off: the same ones, but for a requirement that one creature
    /// makes of others or has because of others.
    causes: Bitboard<S>,
    /// How many permanents say so, each a requirement of its own on each of the creatures.
    permanents: u32,
}

/// Whether some card of the game says it.
#[inline]
pub(super) fn possible<L: Layout>(s: &State<L>, t: &GameTable) -> bool {
    let of_kind = t.rules_of(RuleKind::AllAttackIfAnyDoes);
    if s.shares_turns() {
        return !of_kind.is_empty()
            || !t.rules_of(RuleKind::AttacksIfOthersAttack).is_empty()
            || !t.rules_of(RuleKind::AllAttackIfThisDoes).is_empty();
    }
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
    let mut sets: Vec<Together<L::Slot>> = Vec::new();
    for (maker, id, you) in makers(s, t, RuleKind::AllAttackIfAnyDoes) {
        let rule = t.rule(id);
        let Governed::AllAttackIfAnyMatchingDoes(filter) = rule.what else {
            continue;
        };
        let attacking = (s.active_players()).filter(|player| s.is_for(&rule.players, player, you));
        if attacking.is_empty() {
            continue;
        }
        let words = s.words_of(maker);
        let creatures: Bitboard<L::Slot> = (s.permanents_with_derived())
            .filter(|(slot, d)| {
                attacking.contains(d.controller)
                    && d.types.contains(Types::CREATURE)
                    && filter.matches(s, t, *slot, you, &words)
            })
            .map(|(slot, _)| slot)
            .collect();
        add(&mut sets, creatures, creatures, 1);
    }
    if s.shares_turns() {
        for player in s.active_players().in_seat_order() {
            sets_of_each_player(s, t, player, &mut sets);
        }
    }
    sets
}

/// Adds to `sets` the requirement of `permanents` abilities that `creatures` attack if one of
/// `causes` does.
fn add<S: SlotId>(
    sets: &mut Vec<Together<S>>,
    creatures: Bitboard<S>,
    causes: Bitboard<S>,
    permanents: u32,
) {
    if creatures.is_empty() || permanents == 0 {
        return;
    }
    if let Some(same) =
        (sets.iter_mut()).find(|set| set.creatures == creatures && set.causes == causes)
    {
        same.permanents += permanents;
    } else {
        sets.push(Together {
            creatures,
            causes,
            permanents,
        });
    }
}

/// Adds to `sets` the requirements that some attacker of `player` sets off and that are about
/// that player's creatures alone: those of every creature ([`Governed::AllAttackIfAnyDoes`]), those
/// of one creature because another attacks ([`super::if_others`]), and those that one creature
/// makes of the others ([`super::if_this`]).
#[cold]
#[inline(never)]
fn sets_of_each_player<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    sets: &mut Vec<Together<L::Slot>>,
) {
    let theirs: Bitboard<L::Slot> = (s.permanents_with_derived())
        .filter(|(_, d)| d.controller == player && d.types.contains(Types::CREATURE))
        .map(|(slot, _)| slot)
        .collect();
    let every = makers(s, t, RuleKind::AllAttackIfAnyDoes)
        .filter(|&(_, id, you)| {
            let rule = t.rule(id);
            matches!(rule.what, Governed::AllAttackIfAnyDoes)
                && s.is_for(&rule.players, player, you)
        })
        .fold(0, |count, _| count + 1);
    add(sets, theirs, theirs, every);
    let brings = t.rules_of(RuleKind::AllAttackIfThisDoes);
    for &slot in s.battlefield() {
        if theirs.contains(slot) {
            let one = Bitboard::single(slot);
            add(sets, one, theirs, if_others::count(s, t, slot));
            if !brings.is_empty() {
                add(sets, theirs, one, if_this::said_by(s, t, slot, brings));
            }
        }
    }
}

/// How many such requirements the creature in `slot` has now that some creature it must attack
/// together with, or itself, is declared as an attacker.
#[inline]
pub(super) fn count<L: Layout>(s: &State<L>, t: &GameTable, slot: L::Slot) -> u32 {
    if possible(s, t) {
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
        .filter(|set| set.creatures.contains(slot) && !(set.causes & declared).is_empty())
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
    /// Whether the creatures named by [`Scene::must_have`] count [`Scene::PRESENT`] more each.
    seeks: bool,
}

impl<S: SlotId> Default for Scene<S> {
    fn default() -> Scene<S> {
        Scene {
            more: Vec::new(),
            begun: Vec::new(),
            out: Bitboard::EMPTY,
            each: 0,
            seeks: false,
        }
    }
}

impl<S: SlotId> Scene<S> {
    /// What a creature that this scene must have attack counts beside its requirements: more than all of
    /// them together, so that a declaration reaches it only with that creature.
    const PRESENT: u32 = 1 << 20;

    /// The creatures that this scene has attack because each alone sets off a requirement of others,
    /// which those may obey without it. Every other requirement is of creatures that set it off
    /// themselves.
    pub(super) fn must_have(&self) -> Bitboard<S> {
        (self.more.iter())
            .filter(|set| !(set.creatures & !set.causes).is_empty())
            .fold(Bitboard::EMPTY, |all, set| all | set.causes)
    }

    /// What the picks of this scene must reach beside the requirements to be obeyed: that each creature
    /// of [`Scene::must_have`] attacks, but for those that `owes` a cost, which count nothing.
    pub(super) fn presence(&self, owes: &dyn Fn(S) -> bool) -> u32 {
        if !self.seeks {
            return 0;
        }
        let present = self.must_have().filter(|slot| !owes(slot));
        present.one_per_stack().count() * Self::PRESENT
    }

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
            + if self.seeks && self.must_have().contains(slot) {
                Self::PRESENT
            } else {
                0
            }
    }

    /// The same requirements, whether or not what sets them off attacks.
    pub(super) fn without_presence(&self) -> Scene<S> {
        Scene {
            seeks: false,
            ..self.clone()
        }
    }

    /// The same requirements with every creature free to attack, as the most that can be obeyed is
    /// counted.
    pub(super) fn with_everyone(&self) -> Scene<S> {
        Scene {
            out: Bitboard::EMPTY,
            seeks: false,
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
            seeks: false,
        }
    }
}

/// The declaration before any attacker had taken a place, with its layer results recomputed:
/// a static ability may read who is attacking.
pub(super) fn before_attackers<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    declared: Bitboard<L::Slot>,
) -> Result<State<L>, Full> {
    let mut start = s.clone();
    for &slot in s.battlefield() {
        if declared.contains(slot)
            && let Some(permanent) = s.permanent_at(slot)
        {
            start.remove_from_combat(permanent);
        }
    }
    crate::continuous::layers::refresh(&mut start, t, &mut Sink::default())?;
    Ok(start)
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
        (sets(s, t).into_iter()).partition(|set| !(set.causes & declared).is_empty());
    let mut scenes = vec![Scene {
        more: Vec::new(),
        begun,
        out: Bitboard::EMPTY,
        each: 0,
        seeks: true,
    }];
    // Requirements with the same causes are set off together.
    let mut waiting = waiting;
    while let Some(set) = waiting.first().copied() {
        let (off, rest): (Vec<_>, Vec<_>) =
            (waiting.into_iter()).partition(|other| other.causes == set.causes);
        waiting = rest;
        let with: Vec<_> = (scenes.iter())
            .map(|scene| {
                let mut scene = scene.clone();
                scene.more.extend(&off);
                scene
            })
            .collect();
        for scene in &mut scenes {
            scene.out |= set.causes;
        }
        scenes.extend(with);
    }
    scenes
}
