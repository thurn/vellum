//! Escalate whose cost is not mana ([`vellum_card::Ability::modal_escalating`]): "Escalate—Discard
//! a card." and "Escalate—Tap an untapped creature you control." The caster pays the part once for
//! each mode chosen beyond the first (see CR 702.120a), all of them together, so two more modes
//! discard two cards at once.
//!
//! Implements: none. Pays the additional cost that `casting::costs::modes` counts.
//!
//! The part is not among [`Face::cost_parts`], because how often it is paid is known only once the
//! modes are chosen. It has an index of its own, [`PART`], and is paid before the parts that do.

use crate::bitboard::Bitboard;
use crate::card::{Castings, Chosen, CostAction, CostPart, Face, ModePicks};
use crate::engine::collapse;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::state::{Casting, PayingObjects, StackEntry, State};
use crate::table::{Capability, GameTable};
use crate::zones::tokens::stack::split_one;
use vellum_kernel::Number as _;
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::super::splice;
use super::{ask_for_objects, candidates, other_parts_payable, pay, pay_with_all};

/// The index the casting steps give the escalate part of a spell, past any it prints and beside
/// waterbend's.
pub(in crate::casting) const PART: u8 = u8::MAX - 4;

/// The part that `face`, cast with `costs`, pays for each mode beyond the first, if it has one.
#[inline]
pub(crate) fn part_of(t: &GameTable, face: &Face, costs: Castings) -> Option<&'static CostPart> {
    if t.can(Capability::CostedModes) {
        listed_on(face, costs)
    } else {
        None
    }
}

#[cold]
#[inline(never)]
fn listed_on(face: &Face, costs: Castings) -> Option<&'static CostPart> {
    face.spell_ability_with(costs)?.escalation_part()
}

/// Whether the spell of `entry` has escalate whose cost is not mana.
pub(in crate::casting) fn escalates<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> bool {
    (entry.ability_in(t)).is_some_and(|ability| ability.escalation_part().is_some())
}

/// The escalate payment of one spell: how many objects its caster gives up, and what for.
struct Escalation<'a, L: Layout> {
    t: &'a GameTable,
    player: Seat,
    spell: L::Slot,
    face: &'a Face,
    costs: Castings,
    action: CostAction,
    chosen: &'static Chosen,
}

impl<'a, L: Layout> Escalation<'a, L> {
    /// The payment for the card in `spell`, with the number of modes beyond the first that the
    /// spell remembers. `None` where it owes nothing, as before its modes are chosen.
    fn of(
        s: &State<L>,
        t: &'a GameTable,
        player: Seat,
        spell: L::Slot,
        face: &'a Face,
        costs: Castings,
    ) -> Option<(Self, u8)> {
        let part = part_of(t, face, costs)?;
        let left = s.spell_modes(spell).len().saturating_sub(1);
        let CostPart::Chosen(action, chosen) = part else {
            unreachable!("the card table refuses any other escalate cost");
        };
        let escalation = Escalation {
            t,
            player,
            spell,
            face,
            costs,
            action: *action,
            chosen,
        };
        (left > 0).then_some((escalation, left))
    }

    /// The payment of the spell on top of the stack.
    #[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
    fn of_top(s: &State<L>, t: &'a GameTable) -> Option<(Self, u8)> {
        let entry = s.stack().last()?;
        let spell = entry.spell()?.slot;
        let face = t.def(entry.card()).face(entry.face());
        Self::of(s, t, entry.controller(), spell, face, entry.costs())
    }

    /// The objects that can still pay: never the spell itself, and never a permanent already
    /// tapped for another part of the cost (see CR 118.3).
    fn able(&self, s: &State<L>) -> Bitboard<L::Slot> {
        candidates(s, self.t, self.player, self.spell, self.action, self.chosen)
            & !super::super::reduced::tapped(s, self.t)
    }

    /// Whether the spell has another part, which may take one of the same objects.
    fn shares(&self, s: &State<L>) -> bool {
        splice::cost_parts(s, self.t, self.spell, self.face, self.costs)
            .next()
            .is_some()
    }

    /// Whether `left` more objects can be picked beside `picked`, so that the spell's other parts
    /// can still be paid once all of them have paid. Each pick is tried on a copy of the state.
    fn completes(&self, s: &State<L>, picked: Bitboard<L::Slot>, left: u8) -> Result<bool, Full> {
        let able = self.able(s) & !picked;
        if s.each_token(able).count() < u64::from(left) {
            return Ok(false);
        }
        if !self.shares(s) {
            return Ok(true);
        }
        if left == 0 {
            let mut paid = s.clone();
            crate::coverage::without_recording(|| {
                let mut sink = Sink::off();
                let (action, chosen) = (self.action, self.chosen);
                pay_with_all(
                    &mut paid,
                    self.t,
                    &mut sink,
                    action,
                    chosen,
                    self.player,
                    picked,
                )
            })?;
            let (face, costs) = (self.face, self.costs);
            return other_parts_payable(&paid, self.t, self.player, self.spell, face, costs);
        }
        for &slot in s.in_game_order(self.t, collapse(s, able))?.as_slice() {
            if self.completes_with(s, picked, left, slot)? {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// [`Self::completes`] with `slot` as the next of the `left` picks.
    fn completes_with(
        &self,
        s: &State<L>,
        mut picked: Bitboard<L::Slot>,
        left: u8,
        slot: L::Slot,
    ) -> Result<bool, Full> {
        let mut after = s.clone();
        let one =
            crate::coverage::without_recording(|| split_one(&mut after, &mut Sink::off(), slot))?;
        picked.insert(one);
        self.completes(&after, picked, left - 1)
    }
}

/// Whether `player` has the objects to pay escalate for the modes the spell of the card in `slot`
/// remembers, beside its other parts.
#[cold]
#[inline(never)]
pub(in crate::casting) fn payable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Result<bool, Full> {
    match Escalation::of(s, t, player, slot, face, costs) {
        Some((escalation, left)) => escalation.completes(s, Bitboard::EMPTY, left),
        None => Ok(true),
    }
}

/// `s` as it is once the modes `picks` are chosen for the spell on top of the stack, for the
/// payment checks to read, if escalate's objects can pay for that many. The mana is the
/// caller's to check, in the state returned.
#[cold]
#[inline(never)]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(in crate::casting) fn with_modes<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    picks: ModePicks,
) -> Result<Option<State<L>>, Full> {
    let mut chosen = s.clone();
    chosen.choose_modes(picks)?;
    set_apart(&mut chosen, t, &mut Sink::off())?;
    let Some((escalation, left)) = Escalation::of_top(&chosen, t) else {
        return Ok(Some(chosen));
    };
    let fits = escalation.completes(&chosen, Bitboard::EMPTY, left)?;
    Ok(fits.then_some(chosen))
}

/// Pays the parts of the spell on top of the stack once its mana is paid: escalate's objects
/// first, which its caster is asked for, and then the others ([`pay`]).
pub(in crate::casting) fn pay_spell<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    c: Casting<L>,
) -> Result<(), Full> {
    if t.can(Capability::CostedModes)
        && let Some((_, left)) = Escalation::of_top(s, t)
    {
        ask_for_objects(s, c, PART, left);
        return Ok(());
    }
    if t.can(Capability::Replicate) && !c.replicates.is_zero() {
        return super::squad::pay_spell(s, t, sink, c);
    }
    pay(s, t, sink, c, 0)
}

/// Those of `able` that may be picked next for escalate and leave the spell's other parts payable.
#[cold]
#[inline(never)]
pub(super) fn completable<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    paying: &PayingObjects<L>,
    able: Bitboard<L::Slot>,
) -> Result<Bitboard<L::Slot>, Full> {
    let (escalation, _) = Escalation::of_top(s, t).expect("a spell paying for escalate");
    let able = able & escalation.able(s);
    if !escalation.shares(s) {
        return Ok(able);
    }
    let mut completable = Bitboard::EMPTY;
    for &slot in s.in_game_order(t, able)?.as_slice() {
        if escalation.completes_with(s, paying.chosen, paying.left, slot)? {
            completable.insert(slot);
        }
    }
    Ok(completable)
}

/// The creatures kept for the escalate cost of the spell being cast, on top of the stack, while
/// convoke or another keyword taps permanents for its mana, which happens first. Asked only of the
/// spell being cast: one already cast remembers its modes too, and owes nothing.
#[inline]
pub(in crate::casting) fn reserved<L: Layout>(s: &State<L>, t: &GameTable) -> Bitboard<L::Slot> {
    if t.can(Capability::CostedModes) {
        Reserve::of_top(s, t).map_or(Bitboard::EMPTY, |reserve| reserve.kept)
    } else {
        Bitboard::EMPTY
    }
}

/// The creatures [`reserved`] keeps: as many as escalate taps, and those that share no color with
/// the spell before the others, since they pay the least of its mana.
struct Reserve<L: Layout> {
    kept: Bitboard<L::Slot>,
    /// A stack of tokens of which only this many are needed ([`set_apart`]).
    split: Option<(L::Slot, u64)>,
}

impl<L: Layout> Reserve<L> {
    #[cold]
    #[inline(never)]
    fn of_top(s: &State<L>, t: &GameTable) -> Option<Self> {
        let (escalation, left) = Escalation::of_top(s, t)?;
        if escalation.action != CostAction::Tap {
            return None;
        }
        let colors = s.colors(t, escalation.spell);
        let able = escalation.able(s);
        let shares = able.filter(|slot| s.colors(t, slot).intersects(colors));
        let mut left = u64::from(left);
        let mut kept = Bitboard::EMPTY;
        let mut split = None;
        // Whole objects first. A stack of more tokens than are needed is kept only without them.
        for set in [able & !shares, shares] {
            for &slot in s.battlefield().iter().filter(|&&slot| set.contains(slot)) {
                let count = s.multiplicity(slot);
                if count <= left {
                    kept.insert(slot);
                    left -= count;
                } else if left > 0 && split.is_none() {
                    split = Some(slot);
                }
            }
        }
        let split = split.filter(|_| left > 0).map(|slot| (slot, left));
        if let Some((slot, _)) = split {
            kept.insert(slot);
        }
        Some(Reserve { kept, split })
    }
}

/// Once the modes are chosen, parts the tokens kept for escalate from a stack of more of them, so
/// that the rest can still convoke the spell ([`reserved`]).
pub(in crate::casting) fn set_apart<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    if L::Multiplicity::SUPPORTED
        && t.can(Capability::CostedModes)
        && t.can(Capability::PaysWithObjects)
        && let Some((slot, count)) = Reserve::of_top(s, t).and_then(|reserve| reserve.split)
    {
        s.split_token_stack(sink, slot, count)?;
    }
    Ok(())
}

/// The payment that follows the part at `index`: escalate's comes before every other.
pub(super) const fn after(index: u8) -> u8 {
    if index == PART { 0 } else { index + 1 }
}

/// The escalate part of the spell `entry`, for the step that pays it.
pub(super) fn listed<L: Layout>(t: &GameTable, entry: &StackEntry<L>) -> Option<&'static CostPart> {
    entry.ability_in(t)?.escalation_part()
}

/// Whether the spell on top of the stack is paying for escalate with the part at `index`.
#[inline]
pub(super) const fn is(index: u8) -> bool {
    index == PART
}
