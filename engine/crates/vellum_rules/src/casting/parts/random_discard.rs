//! Pays a cost's random discard ([`crate::card::CostPart::DiscardAtRandom`]): cards chosen at
//! random from the payer's hand and put into their graveyard, after every other part of the cost.
//!
//! Implements: none. Pays a random discard cost last, as the parent module's payment order says.

use crate::card::{CostAction, CostPart};
use crate::fixed::Full;
use crate::layout::{Layout, Queue};
use crate::replacement::event::{self, Sink};
use crate::state::State;
use crate::table::GameTable;
use vellum_kernel::reference::Hand;

use super::super::steps::top;
use super::paid::keeps_paid;

/// Discards the cards the cost of the ability on top of the stack asks for at random, once every
/// other part of it is paid (see [CR 601.2h]): "First, they pay all costs that don't involve
/// random elements or moving objects from the library to a public zone, in any order. Then they
/// pay all remaining costs in any order."
///
/// For a single discarded card whose ability reads what was discarded, the card is recorded on
/// the stack entry before it moves so `State::record_departing_sources` keeps its last-known
/// information (see [CR 608.2h]).
///
/// [CR 601.2h]: https://yawgatog.com/resources/magic-rules/#R6012h
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub(super) fn pay_last<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
) -> Result<(), Full> {
    let entry = top(s);
    let Some(n) = entry.ability_in(t).and_then(|a| {
        a.cost().parts().iter().find_map(|part| {
            if let CostPart::DiscardAtRandom(n) = part {
                Some(*n)
            } else {
                None
            }
        })
    }) else {
        return Ok(());
    };
    let player = entry.controller();
    let keeps_one = n == 1 && keeps_paid(t, entry, CostAction::Discard, None);
    let mut hand = s.cards_in(player, Hand).slots();
    crate::chance::track_discard_candidates(s, t, sink, player, hand, i64::from(n));
    let mut ordered = L::Queue::<L::Slot, 128>::default();
    let picked = usize::from(n).min(hand.count() as usize);
    for _ in 0..picked {
        let slot = crate::chance::pick_at_random(s, t, sink, hand)?;
        hand.remove(slot);
        ordered.push(slot)?;
    }
    if keeps_one && let Some(&slot) = ordered.as_slice().first() {
        let object = s.object_ref(slot);
        s.record_paid_object(object);
    }
    if !ordered.as_slice().is_empty() {
        event::discard_in_order(s, t, sink, player, ordered.as_slice())?;
    }
    Ok(())
}
