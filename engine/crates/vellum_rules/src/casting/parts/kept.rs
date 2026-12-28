//! The creatures kept for the parts of a spell's cost that tap a number of them, as conspire's "tap
//! two untapped creatures you control that each share a color with it" does, while convoke,
//! improvise or delve pays for the spell's mana, which happens first ([`super::pay`]).
//!
//! Implements: none. An untapped permanent pays for one part of a cost (see CR 118.3).

use crate::bitboard::Bitboard;
use crate::card::{Castings, CostAction, CostPart, Face, Measure, Words};
use crate::filter::{Evaluate as _, Filter};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::Sink;
use crate::state::{StackEntry, StackItem, State, Zone};
use crate::table::{Capability, GameTable};
use vellum_kernel::stacks::TokenMultiplicity as _;

use super::super::splice;
use super::candidates;

/// The creatures kept for the parts of casting `face` of the card in `slot` with `costs` that tap a
/// number of permanents. Tapping another creature for the spell or exiling a card for it leaves them
/// the same, so each step that pays with objects finds the same ones. The steps that pay with mana
/// don't read them: they check that the part can still be paid. Its caster may tap others for it.
///
/// Those that make no mana are kept first, and of them those with the fewest colors, since the
/// others can pay more of the spell's mana. A stack of like tokens is kept whole until
/// [`set_apart`] parts it.
#[inline]
pub(in crate::casting) fn reserved<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Bitboard<L::Slot> {
    if taps(s, t, slot, face, costs) {
        found(s, t, player, slot, face, costs).creatures
    } else {
        Bitboard::EMPTY
    }
}

/// Whether casting `face` with `costs` may tap a number of permanents. Most spells cost mana alone.
#[inline]
fn taps<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> bool {
    t.can(Capability::UsesPermanentToCast) && !splice::mana_alone(s, t, slot, face, costs)
}

/// [`reserved`] for the spell of `entry`, which is being cast. None for an ability.
#[inline]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(in crate::casting) fn reserved_by<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    entry: &StackEntry<L>,
) -> Bitboard<L::Slot> {
    let StackItem::Spell {
        object,
        card,
        face,
        costs,
        ..
    } = entry.item
    else {
        return Bitboard::EMPTY;
    };
    let face = t.def(card).face(face);
    reserved(s, t, entry.controller(), object.slot, face, costs)
}

/// What [`reserved`] keeps, and a stack of like tokens of which only this many are needed
/// ([`set_apart`]).
struct Kept<L: Layout> {
    creatures: Bitboard<L::Slot>,
    split: Option<(L::Slot, u64)>,
}

#[cold]
#[inline(never)]
fn found<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Kept<L> {
    let mut kept = Kept {
        creatures: Bitboard::EMPTY,
        split: None,
    };
    for part in splice::cost_parts(s, t, slot, face, costs) {
        let CostPart::Chosen(CostAction::Tap, chosen) = part else {
            continue;
        };
        let (Zone::Battlefield, Measure::Count(n)) = (chosen.zone, chosen.measure) else {
            continue;
        };
        let able = candidates(s, t, player, slot, CostAction::Tap, chosen) & !kept.creatures;
        let makes_mana = |slot| Filter::HasManaAbility.matches(s, t, slot, player, &Words::NONE);
        let mut left = u64::from(n);
        let mut larger = None;
        // Whole objects first. A stack of more tokens than are needed is kept only without them.
        let order = able.sorted(|slot| (makes_mana(slot), s.colors(t, slot).0.count_ones(), slot));
        for (_, _, slot) in order {
            let count = s.multiplicity(slot);
            if count <= left {
                kept.creatures.insert(slot);
                left -= count;
            } else if larger.is_none() {
                larger = Some(slot);
            }
        }
        if left > 0
            && let Some(slot) = larger
        {
            kept.creatures.insert(slot);
            kept.split = kept.split.or(Some((slot, left)));
        }
    }
    kept
}

/// Parts the tokens that [`reserved`] keeps from a stack of more of them, so that the rest can still
/// pay for the mana of the spell of `face` that `player` casts from the card in `slot` with `costs`.
#[inline]
pub(in crate::casting) fn set_apart<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Result<(), Full> {
    if L::Multiplicity::SUPPORTED
        && t.can(Capability::PaysWithObjects)
        && taps(s, t, slot, face, costs)
    {
        // Each part that taps creatures may need one stack parted.
        while let Some((stack, count)) = found(s, t, player, slot, face, costs).split {
            s.split_token_stack(sink, stack, count)?;
        }
    }
    Ok(())
}

/// [`set_apart`] for the spell just put on the stack.
#[inline]
#[allow(clippy::disallowed_methods, reason = "reads the face being cast")]
pub(in crate::casting) fn set_apart_for_top<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let StackItem::Spell {
        object,
        controller,
        card,
        face,
        costs,
        ..
    } = super::top(s).item
    else {
        return Ok(());
    };
    let face = t.def(card).face(face);
    set_apart(s, t, sink, controller, object.slot, face, costs)
}
