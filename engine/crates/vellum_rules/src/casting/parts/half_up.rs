//! The part of a spell's cost that sacrifices half of its caster's permanents of a kind, rounded up
//! ([`vellum_card::Measure::HalfUp`]): "As an additional cost to cast this spell, sacrifice half
//! the lands you control, rounded up."
//!
//! The permanents are counted as the total cost is determined ([CR 601.2f]): "Then the resulting
//! total cost becomes “locked in.” If effects would change the total cost after this time, they
//! have no effect." Mana abilities are activated after that (see CR 601.2g), so a land that one
//! sacrifices still counts toward the half. The spell keeps the number as its X from then on, and
//! the steps that pay the part read it there, as they read the X of "sacrifice X lands".
//!
//! Implements: none. Counts the objects of a part the parent module declares.
//!
//! [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f

use crate::card::{Castings, Chosen, CostAction, CostPart, Face, Words};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Number as _};
use crate::state::{StackItem, State};
use crate::table::{Capability, GameTable};

use super::super::splice;
use super::super::steps::top;
use super::{candidates_through, step_count};

/// Half of the permanents of `player` that `chosen` names, rounded up. Each of them counts, one
/// that can't be sacrificed too: choosing asks nothing of a permanent but the filter.
pub(super) fn of<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    itself: L::Slot,
    chosen: &Chosen,
    words: Words,
) -> u64 {
    let every = candidates_through(s, t, player, itself, CostAction::Choose, chosen, words);
    s.each_token(every).count().div_ceil(2)
}

/// The half that casting `face` of the card in `slot` with `costs` would take of the permanents
/// `player` controls now. None where no part of the cost is such a half. One test in a game with
/// no such card.
#[inline]
pub(in crate::casting) fn counted<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Option<u64> {
    if !t.can(Capability::CostsHalf) {
        return None;
    }
    counted_in_parts(s, t, player, slot, face, costs)
}

/// [`counted`], read from the parts of the cost.
#[cold]
#[inline(never)]
fn counted_in_parts<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Option<u64> {
    let chosen = splice::cost_parts(s, t, slot, face, costs).find_map(CostPart::halved)?;
    Some(of(s, t, player, slot, chosen, s.words_as_spell(slot)))
}

/// [`counted`] as the steps that pay with objects count them, and 0 with no such part.
pub(super) fn owed<L: Layout>(
    s: &State<L>,
    t: &GameTable,
    player: Seat,
    slot: L::Slot,
    face: &Face,
    costs: Castings,
) -> Result<u8, Full> {
    step_count(counted(s, t, player, slot, face, costs).unwrap_or(0))
}

/// Has the spell on top of the stack keep the half it asks for as its X. Nothing for an ability or
/// another spell.
#[inline]
#[allow(clippy::disallowed_methods, reason = "the face being cast")]
pub(in crate::casting) fn lock_in<L: Layout>(s: &mut State<L>, t: &GameTable) -> Result<(), Full> {
    let entry = top(s);
    let StackItem::Spell {
        object,
        card,
        face,
        costs,
        ..
    } = entry.item
    else {
        return Ok(());
    };
    let face = t.def(card).face(face);
    if splice::no_cost_parts(s, t, object.slot, face, costs) {
        return Ok(());
    }
    if let Some(half) = counted(s, t, entry.controller(), object.slot, face, costs) {
        s.announce_x(L::Count::try_from_u64(half).ok_or(Full::here())?);
    }
    Ok(())
}
