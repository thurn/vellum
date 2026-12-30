//! Which player puts each permanent onto the battlefield, for "unless that player ... put a nontoken
//! permanent onto the battlefield during their last turn" ([`vellum_card::Tally::PutNontoken`]).
//! That player need not be the one under whose control it enters.
//!
//! Implements: none. Notes a per-turn count that a card reads.

use super::{Entry, PreparedMove, Reason, Sink, move_batch_to};
use crate::bitboard::Bitboard;
use crate::fixed::Full;
use crate::ids::Seat;
use crate::layout::Layout;
use crate::state::{State, Zone};
use crate::table::GameTable;
use crate::zone::Place;
use vellum_kernel::trackers::Count;

/// Moves `objects` onto the battlefield, put there by `player`: the controller of a permanent spell
/// as it resolves, or the player who plays a land they own. Only a game with a card that asks who
/// put a permanent there does more than [`super::move_batch`], after one load of the table.
#[inline]
pub(crate) fn put_batch<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    objects: Bitboard<L::Slot>,
    reason: Reason,
    entry: Entry<L>,
) -> Result<(), Full> {
    if t.tallies().notes_putters() || t.can(crate::table::Capability::NotesPutters) {
        return named(s, t, sink, player, objects, Place::Top, reason, entry);
    }
    super::move_batch(s, t, sink, objects, Zone::Battlefield, reason, entry)
}

/// Moves `objects` onto the battlefield with `player` named as the one who puts them there
/// ([`Sink::taker`]) for the length of the batch.
#[cold]
#[inline(never)]
#[allow(clippy::too_many_arguments)]
pub(super) fn named<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    sink: &mut Sink<L>,
    player: Seat,
    objects: Bitboard<L::Slot>,
    place: Place,
    reason: Reason,
    entry: Entry<L>,
) -> Result<(), Full> {
    let before = sink.taker.replace(player);
    let to = Zone::Battlefield;
    let result = move_batch_to(s, t, sink, objects, to, place, reason, entry);
    sink.taker = before;
    result
}

/// Counts each nontoken permanent of `moves` that entered the battlefield for the player who put it
/// there. The batch names that player, but for two kinds of move. A card from a hand or a library
/// that enters under its owner's control was put there by its owner, though another player's
/// instruction may have told them to ("each player may put ... from their hand onto the
/// battlefield", or Chaos Warp's "If it's a permanent card, they put it onto the battlefield"). A
/// permanent that returns as what exiled it leaves the battlefield is counted for nobody, since no
/// player is instructed to put it (see CR 610.3).
///
/// Before the first turn nothing is counted: a permanent that a player begins the game with (see
/// CR 103.6a) was put there in no turn of theirs.
#[cold]
#[inline(never)]
pub(super) fn note<L: Layout>(
    s: &mut State<L>,
    t: &GameTable,
    named: Option<Seat>,
    moves: &[PreparedMove<L>],
    reason: Reason,
) -> Result<(), Full> {
    if s.turn().number() == 0 {
        return Ok(());
    }
    for &(slot, from, dest, entry, _) in moves {
        if dest != Zone::Battlefield || s.object(slot).is_token() || reason == Reason::Return {
            continue;
        }
        let owner = s.object(slot).owner();
        let own_card = matches!(from, Zone::Hand | Zone::Library)
            && (entry.controller.is_none() || entry.controller == owner);
        let putter = if own_card { owner } else { named };
        if let Some(player) = putter.or(owner) {
            s.count(t, Count::NontokensPut, player)?;
        }
    }
    Ok(())
}
