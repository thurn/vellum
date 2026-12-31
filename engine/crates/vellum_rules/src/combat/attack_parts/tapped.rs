//! Creatures tapped as a cost to attack or block, beside mana that the same declaration costs.
//!
//! A creature that makes mana can't be tapped for both. The active player "has a chance to activate
//! mana abilities" (see [CR 508.1i]) before costs are paid, so one who tapped such a creature for
//! mana could be left with no creature for the other cost. The creatures are therefore chosen and
//! tapped first, and the declaration and each pick keep a way to pay all of it ([`leaves_mana`]).
//!
//! [CR 508.1i]: https://yawgatog.com/resources/magic-rules/#R5081i
//!
//! Implements: none. The combat module declares the rules of declaring attackers and blockers.

use vellum_card::CostAction;

use super::{Owed, after, ask, assigned, attackers_of, listed, owed};
use crate::PlayerSet;
use crate::bitboard::Bitboard;
use crate::continuous::combat_rules::combat_cost_on_possible;
use crate::engine::interchangeable;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{RuleKind, State};
use crate::table::GameTable;

/// Whether the mana that a declaration costs can be paid while the creatures given make none.
pub(super) type Pays<'a, L> = &'a dyn Fn(Bitboard<<L as Layout>::Slot>) -> Result<bool, Full>;

/// Whether some of `owed` is a creature to tap. All of `owed` is then paid before any mana.
pub(super) fn taps<L: Layout>(owed: &[Owed<L>]) -> bool {
    owed.iter().any(|one| one.action == CostAction::Tap)
}

/// Whether some card of the game makes attacking cost mana.
pub(super) fn mana_possible(t: &GameTable) -> bool {
    !t.rules_of(RuleKind::AttackCost).is_empty() || combat_cost_on_possible(t)
}

/// Asks for the creatures that the attackers of the player who pays after those of `done` owe, if
/// they owe any to be tapped, before any mana is
/// paid. Returns whether it asked.
#[inline]
pub(in crate::combat) fn taps_first<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    done: PlayerSet,
) -> Result<bool, Full> {
    if t.rules_of(RuleKind::AttackCostPart).is_empty() {
        return Ok(false);
    }
    let player = after(s, done);
    Ok(taps(&owed(s, t, player, attackers_of(s, player))) && ask(s, t, sink, done)?)
}

/// Whether `pays` holds for the creatures tapped in some way to pay what `player` owes for `attackers` that is not
/// mana. It is asked once, of no creature, where they owe none to be tapped.
#[inline]
pub(in crate::combat) fn leaves_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    attackers: Bitboard<L::Slot>,
    pays: Pays<'_, L>,
) -> Result<bool, Full> {
    if t.rules_of(RuleKind::AttackCostPart).is_empty() {
        return pays(Bitboard::EMPTY);
    }
    some_way_leaves_mana(s, t, player, attackers, pays)
}

#[cold]
#[inline(never)]
fn some_way_leaves_mana<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    attackers: Bitboard<L::Slot>,
    pays: Pays<'_, L>,
) -> Result<bool, Full> {
    let owed = owed(s, t, player, attackers);
    // What can't be paid with every creature can't be paid with fewer.
    if !pays(Bitboard::EMPTY)? || !taps(&owed) {
        return pays(Bitboard::EMPTY);
    }
    let mut full = None;
    let paid = any_way(s, &owed, &listed(s, attackers), &[], &mut |way| {
        pays(way.iter().copied().collect()).unwrap_or_else(|error| {
            full = Some(error);
            true
        })
    });
    full.map_or(Ok(paid), Err)
}

/// Whether the creature in `slot`, one of those that owe `owed`, can attack something while the mana
/// is still paid for. A cost too large for this layout is found where it is paid.
pub(super) fn leaves_mana_for<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    owed: &[Owed<L>],
    slot: L::Slot,
) -> bool {
    !mana_possible(t)
        || !taps(owed)
        || crate::combat::attackable::pays_beside_tapped(s, t, slot).unwrap_or(true)
}

/// Whether `visit` holds for some set of different permanents that pays all of `owed`, those of
/// `picked` among them. `declared` lists the creatures that attack or block, a stack of tokens once
/// for each: none of those is tapped. Of permanents that nothing tells apart, the first are tried.
pub(super) fn any_way<L: Layout>(
    s: &State<L>,
    owed: &[Owed<L>],
    declared: &[L::Slot],
    picked: &[L::Slot],
    visit: &mut dyn FnMut(&[L::Slot]) -> bool,
) -> bool {
    let able = (owed.iter()).fold(Bitboard::EMPTY, |able, one| able | one.able);
    let busy = |slot| {
        let count = declared.iter().filter(|&&other| other == slot).count();
        if taps(owed) { count as u64 } else { 0 }
    };
    let others: Vec<L::Slot> = (listed(s, able).into_iter())
        .filter(|slot| !picked.contains(slot))
        .flat_map(|slot| {
            let tokens = s.multiplicity(slot).saturating_sub(busy(slot));
            let tokens = usize::try_from(tokens).unwrap_or(usize::MAX);
            std::iter::repeat_n(slot, tokens.min(owed.len()))
        })
        .collect();
    let search = Search { s, owed, others };
    let mut taken = vec![false; search.others.len()];
    search.adds(0, &mut taken, &mut picked.to_vec(), visit)
}

struct Search<'a, L: Layout> {
    s: &'a State<L>,
    owed: &'a [Owed<L>],
    /// What may still pay, each token of a stack by itself.
    others: Vec<L::Slot>,
}

impl<L: Layout> Search<'_, L> {
    /// Whether `visit` holds for some set with `way` and others from number `from` on.
    fn adds(
        &self,
        from: usize,
        taken: &mut [bool],
        way: &mut Vec<L::Slot>,
        visit: &mut dyn FnMut(&[L::Slot]) -> bool,
    ) -> bool {
        if way.len() == self.owed.len() {
            return visit(way);
        }
        for at in from..self.others.len() {
            if (0..at).any(|before| !taken[before] && self.alike(before, at)) {
                continue;
            }
            way.push(self.others[at]);
            taken[at] = true;
            // Permanents that each pay a different one are always part of a full payment, if there is one.
            let found = assigned(self.owed, way).is_some() && self.adds(at + 1, taken, way, visit);
            taken[at] = false;
            way.pop();
            if found {
                return true;
            }
        }
        false
    }

    fn alike(&self, one: usize, other: usize) -> bool {
        let (one, other) = (self.others[one], self.others[other]);
        one == other
            || (interchangeable(self.s, one, other)
                && (self.owed.iter())
                    .all(|owed| owed.able.contains(one) == owed.able.contains(other)))
    }
}
