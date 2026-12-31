//! A spell cast for two costs that each reduce its total cost: its own offering, and the emerge
//! that a rule change gives it, as Herigast's "Each creature spell you cast has emerge." does.
//!
//! Implements: none. Puts together emerge and offering, which `casting::reduced` holds.
//!
//! Offering is an additional cost (see CR 702.48a) and emerge an alternative one (see CR
//! 702.119a), so a player may pay both. A permanent is chosen for each in turn
//! ([`crate::state::CastStep::Reduced`]). Both are remembered on themselves
//! ([`Memo::ReducedWith`]), and the order they were chosen in says which cost each is for
//! ([`State::reductions_in_order`]). The second choice leaves the first permanent out, both
//! reductions come off the one total cost (see CR 601.2f), and both permanents are sacrificed as
//! it is paid (see CR 601.2h).
//!
//! Whether a pair pays is read from a copy of the game in which both are chosen, so that the
//! casting needs no room to name a permanent that is only being tried.

use crate::bitboard::Bitboard;
use crate::card::{Castings, CostAction, Face, KeyedGrants};
use crate::continuous::rule_change::Less;
use crate::decision::Refusal;
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::replacement::event::Sink;
use crate::state::{Casting, Memo, StackEntry, StackItem, State};
use crate::table::GameTable;
use vellum_kernel::memos::Link;

use super::super::costs::{Payability, total_cost_raised};
use super::super::outlets::simulate;
use super::super::parts;
use super::super::steps::top;
use super::{Reduced, candidates, held, less, of_option};

/// The two reduced costs of a cast, in the order their permanents are chosen.
pub(in crate::casting) type Both = [Reduced; 2];

/// The two costs that reduce a cast of `face` with `costs`, if it pays two.
#[inline]
pub(in crate::casting) fn both(face: &Face, costs: Castings) -> Option<Both> {
    // Every cast that pays two is for a given emerge.
    if costs.has_granted_emerge() {
        beside_given_emerge(face, costs)
    } else {
        None
    }
}

#[cold]
#[inline(never)]
fn beside_given_emerge(face: &Face, costs: Castings) -> Option<Both> {
    // Its sacrifice reads no keyword grant.
    let mut paid = costs.paid(face, &KeyedGrants::NONE).filter_map(of_option);
    let both = [paid.next()?, paid.next()?];
    debug_assert!(
        both.iter()
            .all(|(keyword, _)| matches!(keyword.action(), CostAction::Sacrifice)),
        "emerge and offering both sacrifice"
    );
    Some(both)
}

/// [`both`] of the spell `entry`.
#[inline]
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(super) fn both_of<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<Both> {
    match entry.item {
        StackItem::Spell {
            card, face, costs, ..
        } => both(t.def(card).face(face), costs),
        StackItem::Activated { .. } | StackItem::Triggered { .. } => None,
    }
}

/// Why `player` can't cast the card in `slot` for the two costs, if they can't: no two permanents
/// leave the rest of the cost payable. `tries` is as for [`super::refusal`].
#[cold]
#[inline(never)]
pub(in crate::casting) fn refusal_of_both<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    [first, second]: Both,
    tries: impl Fn(Less, Bitboard<L::Slot>) -> Option<Refusal<L>>,
) -> Option<Refusal<L>> {
    let mut refused = Refusal::Cost;
    let seconds = candidates(s, t, player, slot, second);
    for a in collapse(s, candidates(s, t, player, slot, first))
        .one_per_stack()
        .sorted(|slot| slot)
    {
        let mut left = seconds;
        // A stack of like tokens holds a permanent for each cost.
        if s.multiplicity(a) < 2 {
            left.remove(a);
        }
        for b in collapse(s, left).one_per_stack().sorted(|slot| slot) {
            let by = less(s, t, first.0, a).beside(less(s, t, second.0, b));
            let chosen = Bitboard::single(a) | Bitboard::single(b);
            // Two permanents whose reductions pay leave nothing refused.
            refused = tries(by, held(s, t, player, chosen))?;
        }
    }
    Some(refused)
}

/// What the permanents chosen so far for the two costs of the spell in `spell` take off its total
/// cost.
#[cold]
#[inline(never)]
pub(super) fn less_of_both<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    spell: L::Slot,
    both: Both,
) -> Less {
    let chosen = s.reductions_in_order(s.object_ref(spell));
    (both.iter().zip(chosen))
        .filter_map(|(&(keyword, _), slot)| Some(less(s, t, keyword, slot?)))
        .fold(Less::NONE, Less::beside)
}

/// Marks the casting `c` as one whose cost the permanents that remember its spell reduce. What
/// they take off is read from them ([`less_of_both`]), so the amount kept only has to be more than
/// 0, which is no reduction.
fn mark<L: Layout>(c: &mut Casting<L>) -> Result<(), Full> {
    c.activation_reduction = L::Mana::try_from_u64(1).ok_or(Full::here())?;
    Ok(())
}

/// Has the permanent in `slot`, or one token of a stack there, remember the spell on top of the
/// stack as chosen for the next of its costs.
fn remember<L: Layout>(s: &mut State<L>, sink: &mut Sink<L>, slot: L::Slot) -> Result<(), Full> {
    let slot = crate::zones::tokens::stack::split_one(s, sink, slot)?;
    let spell = top(s).spell().expect("a spell cast for reduced costs");
    s.remember(slot, Memo::ReducedWith(Link::to(spell)))
}

/// The permanents that may be chosen for the second cost of the spell `entry` where the first is
/// chosen: those with which the rest of the cost can be paid. With `any`, the first one found
/// alone.
fn seconds<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    second: Reduced,
    raise: i64,
    any: bool,
) -> Result<Bitboard<L::Slot>, Full> {
    let spell = entry.spell().expect("a spell");
    let mut marked = *c;
    mark(&mut marked)?;
    let mut left = candidates(s, t, c.player, spell.slot, second) & !s.reductions_chosen(spell);
    if any {
        left = collapse(s, left);
    }
    let mut able = Bitboard::EMPTY;
    for candidate in left.one_per_stack().sorted(|slot| slot) {
        let after = simulate(s, t, |after, sink| remember(after, sink, candidate))?;
        let cost = total_cost_raised(&after, t, entry, &marked, 0, raise)?;
        // It spends neither permanent, as both remember the spell ([`super::kept`]).
        if Payability::of(&after, t, entry).covers(&after, t, &marked, entry, cost)? {
            able.insert(candidate);
            if any {
                break;
            }
        }
    }
    Ok(able)
}

/// The permanents that may be chosen next for the two costs of the spell `entry`: for the first,
/// those that some second permanent completes, and then the second ones. With `any`, the first one
/// found alone. None once both are chosen.
#[cold]
#[inline(never)]
pub(super) fn able<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    c: &Casting<L>,
    entry: &StackEntry<L>,
    [first, second]: Both,
    raise: i64,
    any: bool,
) -> Result<Bitboard<L::Slot>, Full> {
    let spell = entry.spell().expect("a spell");
    match s.reductions_in_order(spell) {
        [_, Some(_)] => return Ok(Bitboard::EMPTY),
        [Some(_), None] => return seconds(s, t, c, entry, second, raise, any),
        [None, None] => {}
    }
    let mut able = Bitboard::EMPTY;
    let mut left = candidates(s, t, c.player, spell.slot, first);
    if any {
        left = collapse(s, left);
    }
    for candidate in left.one_per_stack().sorted(|slot| slot) {
        let after = simulate(s, t, |after, sink| remember(after, sink, candidate))?;
        if !seconds(&after, t, c, entry, second, raise, true)?.is_empty() {
            able.insert(candidate);
            if any {
                break;
            }
        }
    }
    Ok(able)
}

/// Whether a permanent is still to be chosen for one of the two costs of the spell on top of the
/// stack.
pub(super) fn still_chooses<L: Layout>(s: &State<L>) -> bool {
    let spell = top(s).spell().expect("a spell cast for reduced costs");
    s.reductions_in_order(spell)[1].is_none()
}

/// Chooses the permanent in `slot` for the next of the two costs of the spell being cast.
#[cold]
#[inline(never)]
pub(super) fn choose_next<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    c: &mut Casting<L>,
    slot: L::Slot,
) -> Result<(), Full> {
    remember(s, sink, slot)?;
    mark(c)
}

/// Sacrifices the permanents chosen for the two costs of the spell being cast.
#[cold]
#[inline(never)]
pub(super) fn pay_both<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    both: Both,
) -> Result<(), Full> {
    let spell = top(s).spell().expect("a spell cast for reduced costs");
    // Read before either leaves, since its memo goes with it.
    let taken = s.reductions_in_order(spell);
    debug_assert!(
        taken.iter().all(Option::is_some),
        "a permanent chosen for the emerge or offering cost left"
    );
    for ((keyword, chosen), slot) in both.into_iter().zip(taken) {
        if let Some(slot) = slot {
            super::emerge::note_toughness(s, t, keyword, spell, slot)?;
            let objects = Bitboard::single(slot);
            parts::pay_with_all(s, t, sink, keyword.action(), chosen, player, objects)?;
        }
    }
    Ok(())
}
