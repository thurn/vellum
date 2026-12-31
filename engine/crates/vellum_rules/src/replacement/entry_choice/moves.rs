//! The batches of moves a permanent's own replacement makes as it enters: devour's sacrifice,
//! Mimeoplasm's exile and the return of a permanent to its owner's hand.
//!
//! Implements: none. The parent module says which rules ask for each move.

use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::game::Game;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::replacement::event::{Reason, Sink};
use crate::state::{State, Zone};
use crate::table::GameTable;
use crate::zones;

/// Adds `pick` to the objects that can't be picked again, once `order`, which ends with it, has as
/// many picks of it as it has tokens: a stack of identical tokens is offered as one object.
pub(super) fn use_up<L: Layout>(
    s: &State<L>,
    used: &mut Bitboard<L::Slot>,
    order: &[L::Slot],
    pick: L::Slot,
) {
    let times = order.iter().filter(|&&slot| slot == pick).count();
    if times as u64 >= s.multiplicity(pick) {
        used.insert(pick);
    }
}

/// The objects picked in `order`, with one token taken off its stack for each pick of it, so that
/// each is a permanent of its own and the tokens not picked stay.
pub(super) fn one_by_one<L: Layout>(
    s: &mut State<L>,
    sink: &mut Sink<L>,
    order: &[L::Slot],
) -> Result<Bitboard<L::Slot>, Full> {
    let mut each = Bitboard::EMPTY;
    for &slot in order {
        each.insert(crate::zones::tokens::stack::split_one(s, sink, slot)?);
    }
    Ok(each)
}

/// Sacrifices `permanents` for the permanent in `slot` as it enters. The batch of moves under
/// way keeps what its permanents chose until they move, so the sacrifice, a batch of its own,
/// finds none of it.
pub(super) fn sacrifice<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    permanents: Bitboard<L::Slot>,
) -> Result<(), Full> {
    apart(s, t, sink, slot, |game| {
        let permanents = game.state.permanents_in(permanents);
        crate::actions::sacrifice::sacrifice_all(game, permanents)
    })
}

/// Has `player` exile `cards` for the permanent in `slot` as it enters.
pub(in crate::replacement) fn exile<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    cards: Bitboard<L::Slot>,
) -> Result<(), Full> {
    apart(s, t, sink, slot, |game| {
        crate::actions::exile::exile(game, player, cards)
    })
}

/// Runs `act`, a batch of moves of its own that the entering of the permanent in `slot` causes,
/// with what the batch under way keeps of its permanents' choices set aside.
pub(super) fn apart<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    act: impl FnOnce(&mut Game<'_, L>) -> Result<(), Full>,
) -> Result<(), Full> {
    let values = std::mem::take(&mut sink.chosen);
    let copies = std::mem::take(&mut sink.copies);
    let copied_counters = std::mem::take(&mut sink.copied_counters);
    let exiled = std::mem::take(&mut sink.exiled);
    let secrets = std::mem::take(&mut sink.chosen_secretly);
    let permanents = std::mem::take(&mut sink.chosen_permanents);
    let emblems = std::mem::take(&mut sink.emblems);
    let entered_once = std::mem::take(&mut sink.entered_once);
    let taker = sink.taker.take();
    sink.enter_source(|| s.object_ref(slot));
    let acted = act(&mut Game::new(s, t, sink));
    sink.leave();
    sink.chosen = values;
    sink.copies = copies;
    sink.copied_counters = copied_counters;
    sink.exiled = exiled;
    sink.chosen_secretly = secrets;
    sink.chosen_permanents = permanents;
    sink.emblems = emblems;
    sink.entered_once = entered_once;
    sink.taker = taker;
    acted
}

/// Returns `permanents` to their owners' hands for the permanent in `slot` as it enters, and
/// counts those that left the battlefield.
pub(super) fn return_to_hand<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    permanents: Bitboard<L::Slot>,
) -> Result<u32, Full> {
    apart(s, t, sink, slot, |game| {
        zones::move_all(game, permanents, Zone::Hand, Reason::Effect)
    })?;
    let left = permanents & !s.in_zone(Zone::Battlefield);
    u32::try_from(s.each_token(left).count()).map_err(|_| Full::here())
}
