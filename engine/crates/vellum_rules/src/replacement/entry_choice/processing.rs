//! "As this enters, you may put two cards your opponents own from exile into their owners'
//! graveyards" ([`vellum_card::EntryAction::Process`]): whether to, among which cards, and their
//! move.
//!
//! The cost says which cards there are and how they move ([`process`]).
//!
//! Implements: none. The parent module says which rules ask for the choice.

use vellum_card::{Prompt, Purpose};

use super::{answer, moves};
use crate::bitboard::Bitboard;
use crate::casting::parts::process;
use crate::decision::{Decision, DecisionKind, OPTIONS, Opt};
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::{Layout, Queue as _};
use crate::replacement::event::Sink;
use crate::state::State;
use crate::table::GameTable;

/// The cards that `player` may pick from as the permanent in `slot` enters: none where there are
/// fewer than the `n` it takes, so that nothing is asked (see CR 118.3). Neither the permanent
/// itself nor another object of `batch`, which enters at the same time, is one: it may lie in exile
/// until then.
pub(super) fn candidates<L: Layout>(
    s: &State<L>,
    slot: L::Slot,
    player: Seat,
    n: u8,
    batch: &[L::Slot],
) -> Bitboard<L::Slot> {
    let able = process::candidates(s, player, Some(slot)).filter(|card| !batch.contains(&card));
    if s.unstacked(able).count() < u32::from(n) {
        return Bitboard::EMPTY;
    }
    able
}

/// Whether `player` says yes, asked about the permanent in `slot` before any card is picked.
pub(in crate::replacement) fn agrees<L: Layout>(
    s: &State<L>,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
) -> Result<bool, Full> {
    let mut list = <L::Queue<Opt<L>, OPTIONS>>::default();
    list.push(Opt::Yes)?;
    list.push(Opt::No)?;
    let d = Decision::options(player, DecisionKind::YesNo, list, Prompt::new(Purpose::May))
        .about(Bitboard::single(slot));
    Ok(d.candidates.option(answer(s, sink, &d)?) == Some(Opt::Yes))
}

/// Puts the cards `picked` of `able` into their owners' graveyards for the permanent in `slot` as it
/// enters.
pub(super) fn pay<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    slot: L::Slot,
    player: Seat,
    picked: Bitboard<L::Slot>,
    able: Bitboard<L::Slot>,
) -> Result<(), Full> {
    moves::apart(s, t, sink, slot, |game| {
        process::pay_among(game, player, picked, able).map(|_| ())
    })
}
